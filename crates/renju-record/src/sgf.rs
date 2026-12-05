//! SGF sequence/branch/escape parsing follows the previously inspected Yixin grammar.
//! Extended SDK preservation and setup/metadata handling are SDK additions; not a clean-room claim.
use crate::*;
type Properties = BTreeMap<String, Vec<String>>;
#[derive(Clone, Debug, PartialEq)]
struct Raw {
    props: Properties,
    children: Vec<Raw>,
}
struct Parser {
    chars: Vec<char>,
    at: usize,
    nodes: usize,
}
impl Parser {
    fn space(&mut self) {
        while self.chars.get(self.at).is_some_and(|c| c.is_whitespace()) {
            self.at += 1
        }
    }
    fn take(&mut self, c: char) -> Result<(), RecordError> {
        self.space();
        if self.chars.get(self.at) != Some(&c) {
            return Err(err(format!("SGF expected {c} at {}", self.at)));
        }
        self.at += 1;
        Ok(())
    }
    fn value(&mut self) -> Result<String, RecordError> {
        self.take('[')?;
        let mut out = String::new();
        while let Some(&c) = self.chars.get(self.at) {
            self.at += 1;
            match c {
                ']' => return Ok(out),
                '\\' => {
                    let c = *self
                        .chars
                        .get(self.at)
                        .ok_or_else(|| err("SGF trailing escape"))?;
                    self.at += 1;
                    if c == '\r' {
                        if self.chars.get(self.at) == Some(&'\n') {
                            self.at += 1
                        }
                    } else if c != '\n' {
                        out.push(c)
                    }
                }
                _ => out.push(c),
            }
        }
        Err(err("SGF unterminated value"))
    }
    fn tree(&mut self, depth: usize) -> Result<Raw, RecordError> {
        if depth > 512 {
            return Err(err("SGF nesting limit"));
        }
        self.take('(')?;
        let mut sequence = vec![];
        self.space();
        while self.chars.get(self.at) == Some(&';') {
            if depth + sequence.len() >= 512 {
                return Err(err("SGF path limit"));
            }
            self.at += 1;
            self.nodes += 1;
            if self.nodes > 100_000 {
                return Err(err("SGF node limit"));
            }
            let mut props = Properties::new();
            self.space();
            while self
                .chars
                .get(self.at)
                .is_some_and(|c| c.is_ascii_uppercase())
            {
                let start = self.at;
                while self
                    .chars
                    .get(self.at)
                    .is_some_and(|c| c.is_ascii_uppercase())
                {
                    self.at += 1
                }
                let key: String = self.chars[start..self.at].iter().collect();
                let mut values = vec![self.value()?];
                self.space();
                while self.chars.get(self.at) == Some(&'[') {
                    values.push(self.value()?);
                    self.space();
                }
                if props.insert(key, values).is_some() {
                    return Err(err("duplicate SGF property"));
                }
            }
            sequence.push(Raw {
                props,
                children: vec![],
            });
            self.space();
        }
        let mut last = sequence.pop().ok_or_else(|| err("SGF empty tree"))?;
        while self.chars.get(self.at) == Some(&'(') {
            last.children.push(self.tree(depth + sequence.len() + 1)?);
            self.space();
        }
        self.take(')')?;
        while let Some(mut parent) = sequence.pop() {
            parent.children.push(last);
            last = parent;
        }
        Ok(last)
    }
}
fn parse(text: &str) -> Result<Vec<Raw>, RecordError> {
    if text.len() > 64 * 1024 * 1024 {
        return Err(err("SGF byte limit"));
    }
    let mut p = Parser {
        chars: text.chars().collect(),
        at: 0,
        nodes: 0,
    };
    let mut out = vec![];
    p.space();
    while p.at < p.chars.len() {
        out.push(p.tree(0)?);
        p.space();
    }
    if out.is_empty() {
        return Err(err("SGF empty collection"));
    }
    Ok(out)
}
fn scalar<'a>(p: &'a Properties, k: &str) -> Result<Option<&'a str>, RecordError> {
    match p.get(k) {
        None => Ok(None),
        Some(v) if v.len() == 1 => Ok(Some(v[0].as_str())),
        _ => Err(err(format!("SGF {k} must have one value"))),
    }
}
fn point(s: &str) -> Result<Coord, RecordError> {
    let b = s.as_bytes();
    if b.len() != 2 || !b.iter().all(|c| (b'a'..=b'o').contains(c)) {
        return Err(err("SGF requires aa..oo"));
    }
    Coord::new((b[0] - b'a') as usize, (b[1] - b'a') as usize).map_err(|e| err(e.to_string()))
}
/// Decode a single SGF point with the same validation as the record importer.
pub fn decode_sgf_point(s: &str) -> Result<Coord, RecordError> {
    point(s)
}
fn setup_points(p: &Properties, k: &str) -> Result<Vec<Coord>, RecordError> {
    let mut out = vec![];
    for s in p.get(k).into_iter().flatten() {
        if let Some((a, b)) = s.split_once(':') {
            let (a, b) = (point(a)?, point(b)?);
            if a.x() > b.x() || a.y() > b.y() {
                return Err(err("reversed SGF rectangle"));
            }
            for y in a.y()..=b.y() {
                for x in a.x()..=b.x() {
                    out.push(Coord::new(x as usize, y as usize).unwrap())
                }
            }
        } else {
            out.push(point(s)?);
        }
    }
    Ok(out)
}
fn action(p: &Properties) -> Result<Option<RecordAction>, RecordError> {
    let b = scalar(p, "B")?;
    let w = scalar(p, "W")?;
    let has_setup = ["AB", "AW", "AE", "PL"].iter().any(|k| p.contains_key(*k));
    if (b.is_some() && w.is_some()) || ((b.is_some() || w.is_some()) && has_setup) {
        return Err(err("SGF move/setup conflict"));
    }
    if let Some((s, color)) = b
        .map(|s| (s, Stone::Black))
        .or(w.map(|s| (s, Stone::White)))
    {
        return Ok(Some(if s.is_empty() {
            RecordAction::Pass(color)
        } else {
            RecordAction::Move(Move {
                at: point(s)?,
                stone: color,
            })
        }));
    }
    if has_setup {
        let next = match scalar(p, "PL")? {
            None => None,
            Some("B") => Some(Stone::Black),
            Some("W") => Some(Stone::White),
            _ => return Err(err("invalid PL")),
        };
        let s = SetupDelta {
            black: setup_points(p, "AB")?,
            white: setup_points(p, "AW")?,
            clear: setup_points(p, "AE")?,
            next,
            ..Default::default()
        };
        s.validate()?;
        return Ok(Some(RecordAction::Setup(s)));
    }
    Ok(None)
}
fn import(raw: &Raw, legacy: bool, index: usize) -> Result<GameRecord, RecordError> {
    if scalar(&raw.props, "SZ")? != Some("15") {
        return Err(err("only SZ[15] supported"));
    }
    match scalar(&raw.props, "GM")? {
        Some("4") => (),
        Some("1") if legacy => (),
        None => {
            return Err(err(
                "GM required (use explicit legacy reader for viewer GM[1])",
            ));
        }
        _ => return Err(err("unsupported GM")),
    }
    if scalar(&raw.props, "FF")?.is_some_and(|s| s != "4") {
        return Err(err("only FF[4] supported"));
    }
    if scalar(&raw.props, "CA")?.is_some_and(|s| !s.eq_ignore_ascii_case("UTF-8")) {
        return Err(err("SGF text must be decoded UTF-8"));
    }
    let ru = scalar(&raw.props, "RU")?.unwrap_or("Renju");
    let rules = match ru.to_ascii_lowercase().as_str() {
        "renju" | "taraguchi-10" | "taraguchi10" => RuleSpec::Renju,
        "freestyle" => RuleSpec::Freestyle,
        "exactfive" => RuleSpec::ExactFive,
        _ => return Err(err("unsupported RU; retain original file")),
    };
    let mut r = GameRecord::new(
        RecordId(format!("sgf-{index}")),
        Position::new(Board::empty(), Stone::Black, rules, PlayContext::FreePlay),
    );
    if !raw.props.contains_key("RU") {
        r.metadata
            .extensions
            .insert("assumedLineRules".into(), Value::String("Renju".into()));
    }
    for (k, dest) in [
        ("PB", &mut r.metadata.black),
        ("PW", &mut r.metadata.white),
        ("EV", &mut r.metadata.event),
        ("DT", &mut r.metadata.date),
        ("RE", &mut r.metadata.result),
    ] {
        *dest = scalar(&raw.props, k)?.map(str::to_owned)
    }
    if ru.to_ascii_lowercase().contains("taraguchi") {
        r.metadata.opening.name = Some(ru.into())
    }
    let mut stack = vec![(raw, r.tree.root())];
    while let Some((raw, id)) = stack.pop() {
        if id != r.tree.root()
            && ["GM", "SZ", "FF", "CA", "RU", "PB", "PW", "EV", "DT", "RE"]
                .iter()
                .any(|k| raw.props.contains_key(*k))
        {
            return Err(err("root/game metadata outside root unsupported"));
        }
        let a = action(&raw.props)?;
        let comment = scalar(&raw.props, "C")?.unwrap_or_default().to_string();
        let mut unknown = raw.props.clone();
        for k in [
            "B", "W", "AB", "AW", "AE", "PL", "C", "GM", "SZ", "FF", "CA", "RU", "PB", "PW", "EV",
            "DT", "RE",
        ] {
            unknown.remove(k);
        }
        let n = r.tree.nodes.get_mut(&id).unwrap();
        n.action = a;
        n.annotations = NodeAnnotations {
            comment,
            sgf: unknown,
            ..Default::default()
        };
        for child in &raw.children {
            let child_id = r.tree.append_annotation(id, NodeAnnotations::default())?;
            stack.push((child, child_id));
        }
    }
    // Initial root setup establishes a starting position, rather than a historical move.
    if let Some(RecordAction::Setup(s)) = r.tree.nodes[&r.tree.root()].action.clone() {
        r.metadata.extensions.insert(
            "sourceSgfRootSetup".into(),
            serde_json::to_value(&s).map_err(|e| err(e.to_string()))?,
        );
        let mut editor = BoardEditor::default();
        for at in s.black {
            editor.set(at, Cell::Black)
        }
        for at in s.white {
            editor.set(at, Cell::White)
        }
        r.initial =
            editor.into_position(s.next.unwrap_or(Stone::Black), rules, PlayContext::FreePlay);
        r.tree.nodes.get_mut(&r.tree.root()).unwrap().action = None;
    }
    Ok(r)
}
/// Reads a collection. Extended files verify their standard view before accepting preserved SDK data.
pub fn read_sgf(text: &str) -> Result<Vec<GameRecord>, RecordError> {
    read_impl(text, false)
}
/// Explicit compatibility reader for viewer exports incorrectly marked GM[1].
pub fn read_legacy_viewer_sgf(text: &str) -> Result<Vec<GameRecord>, RecordError> {
    read_impl(text, true)
}
fn read_impl(text: &str, legacy: bool) -> Result<Vec<GameRecord>, RecordError> {
    let raws = parse(text)?;
    raws.into_iter().enumerate().map(|(i,mut raw)|{if let Some(payload)=scalar(&raw.props,"XSDK")?.map(str::to_owned){raw.props.remove("XSDK");let r=read_json(payload.as_bytes())?;let expected=parse(&String::from_utf8(export(&r,false)?.bytes).map_err(|e|err(e.to_string()))?)?;if expected.as_slice()!=[raw]{return Err(err("XSDK payload disagrees with visible SGF; import standard content after explicitly removing stale XSDK"))}Ok(r)}else{import(&raw,legacy,i)}}).collect()
}
fn sgf_point(c: Coord) -> String {
    format!("{}{}", (b'a' + c.x()) as char, (b'a' + c.y()) as char)
}
fn emit_prop(out: &mut String, k: &str, values: &[String]) -> Result<(), RecordError> {
    if k.is_empty() || !k.bytes().all(|b| b.is_ascii_uppercase()) || values.is_empty() {
        return Err(err("invalid SGF property"));
    }
    out.push_str(k);
    for s in values {
        out.push('[');
        for c in s.chars() {
            if c == '\\' || c == ']' {
                out.push('\\')
            }
            out.push(c)
        }
        out.push(']');
    }
    Ok(())
}
fn emit_node(
    out: &mut String,
    r: &GameRecord,
    id: NodeId,
    losses: &mut Vec<ExportLoss>,
) -> Result<(), RecordError> {
    let n = r.tree.node(id)?;
    out.push(';');
    let mut p = n.annotations.sgf.clone();
    for k in ["B", "W", "AB", "AW", "AE", "PL", "C", "XSDK"] {
        if p.contains_key(k) {
            return Err(err("reserved property in raw SGF annotations"));
        }
    }
    if !n.annotations.comment.is_empty() {
        p.insert("C".into(), vec![n.annotations.comment.clone()]);
    }
    if let Some(a) = &n.action {
        match a {
            RecordAction::Move(m) => {
                p.insert(
                    if m.stone == Stone::Black { "B" } else { "W" }.into(),
                    vec![sgf_point(m.at)],
                );
            }
            RecordAction::Pass(s) => {
                p.insert(
                    if *s == Stone::Black { "B" } else { "W" }.into(),
                    vec![String::new()],
                );
            }
            RecordAction::Setup(s) => {
                for (k, v) in [("AB", &s.black), ("AW", &s.white), ("AE", &s.clear)] {
                    if !v.is_empty() {
                        p.insert(k.into(), v.iter().copied().map(sgf_point).collect());
                    }
                }
                if let Some(side) = s.next {
                    p.insert(
                        "PL".into(),
                        vec![if side == Stone::Black { "B" } else { "W" }.into()],
                    );
                }
                if !s.extensions.is_empty() {
                    losses.push(loss(Some(id), "setup.extensions"));
                }
            }
        }
    }
    for (k, v) in &p {
        emit_prop(out, k, v)?;
    }
    if !n.annotations.candidates.is_empty() {
        losses.push(loss(Some(id), "candidates"))
    }
    if !n.annotations.evaluations.is_empty() {
        losses.push(loss(Some(id), "evaluations"))
    }
    if !n.annotations.tags.is_empty() {
        losses.push(loss(Some(id), "tags"))
    }
    if !n.annotations.extensions.is_empty() || !n.extensions.is_empty() {
        losses.push(loss(Some(id), "extensions"))
    }
    Ok(())
}
fn loss(node: Option<NodeId>, field: &str) -> ExportLoss {
    ExportLoss {
        node,
        field: field.into(),
        reason: "not represented by standard SGF; use SDK JSON or extended SGF".into(),
    }
}
fn emit_tree(
    out: &mut String,
    r: &GameRecord,
    mut id: NodeId,
    mut depth: usize,
    losses: &mut Vec<ExportLoss>,
) -> Result<(), RecordError> {
    if depth > 128 {
        return Err(err("SGF branch limit"));
    }
    out.push('(');
    loop {
        if depth >= 511 {
            return Err(err("SGF path limit"));
        }
        emit_node(out, r, id, losses)?;
        depth += 1;
        let children = r.tree.node(id)?.children();
        match children {
            [only] => id = *only,
            [] => break,
            many => {
                for &child in many {
                    emit_tree(out, r, child, depth, losses)?
                }
                break;
            }
        }
    }
    out.push(')');
    Ok(())
}
/// SDK extension preserves IDs and all metadata; standard SGF remains readable independently.
pub fn write_sgf(r: &GameRecord) -> Result<ExportReport, RecordError> {
    export(r, true)
}
/// Portable SGF. Inspect losses before saving; no file is overwritten by this API.
pub fn write_sgf_standard(r: &GameRecord) -> Result<ExportReport, RecordError> {
    export(r, false)
}
fn export(r: &GameRecord, extended: bool) -> Result<ExportReport, RecordError> {
    r.tree.validate()?;
    let mut out = String::from("(;FF[4]GM[4]SZ[15]CA[UTF-8]");
    let mut losses = vec![];
    emit_prop(
        &mut out,
        "RU",
        &[match r.initial.rules() {
            RuleSpec::Renju => "Renju",
            RuleSpec::Freestyle => "Freestyle",
            RuleSpec::ExactFive => "ExactFive",
        }
        .into()],
    )?;
    for (k, v) in [
        ("PB", &r.metadata.black),
        ("PW", &r.metadata.white),
        ("EV", &r.metadata.event),
        ("DT", &r.metadata.date),
        ("RE", &r.metadata.result),
    ] {
        if let Some(v) = v {
            emit_prop(&mut out, k, std::slice::from_ref(v))?
        }
    }
    for (k, value) in [("AB", 1), ("AW", 2)] {
        let v: Vec<_> = r
            .initial
            .board()
            .cells()
            .iter()
            .enumerate()
            .filter(|&(_, v)| *v == value)
            .map(|(i, _)| sgf_point(Coord::from_index(i).unwrap()))
            .collect();
        if !v.is_empty() {
            emit_prop(&mut out, k, &v)?
        }
    }
    emit_prop(
        &mut out,
        "PL",
        &[if r.initial.side_to_move() == Stone::Black {
            "B"
        } else {
            "W"
        }
        .into()],
    )?;
    if extended {
        emit_prop(
            &mut out,
            "XSDK",
            &[String::from_utf8(write_json(r)?).map_err(|e| err(e.to_string()))?],
        )?
    }
    emit_tree(&mut out, r, r.tree.root(), 0, &mut losses)?;
    out.push(')');
    for field in ["record/node IDs", "tree allocator/extensions"] {
        losses.push(loss(None, field))
    }
    if !r.extensions.is_empty() {
        losses.push(loss(None, "record.extensions"))
    }
    if r.metadata.opening != OpeningInfo::default() {
        losses.push(loss(None, "opening"))
    }
    if !r.metadata.extensions.is_empty() {
        losses.push(loss(None, "metadata.extensions"))
    }
    if extended {
        losses.clear()
    }
    if out.len() > 64 * 1024 * 1024 {
        return Err(err("SGF byte limit"));
    }
    Ok(ExportReport {
        bytes: out.into_bytes(),
        losses,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn escaped_crlf_continuation_and_unicode() {
        let s = "(;GM[4]C[日\\\r\n本\\]語\\\\])";
        let raw = parse(s).unwrap();
        assert_eq!(raw[0].props["C"], vec!["日本]語\\"]);
    }
}
