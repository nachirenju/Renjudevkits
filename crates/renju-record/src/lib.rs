//! Stable variation trees, replay and file codecs. No filesystem side effects.
#![doc = include_str!("../README.md")]
mod portable;
mod sgf;

/// Replay viewer-style coordinates from an empty Renju board.
pub fn read_notation(text: &str) -> Result<Game, RecordError> {
    let mut game = Game::from_position(Position::new(
        Board::empty(),
        Stone::Black,
        RuleSpec::Renju,
        PlayContext::FreePlay,
    ))
    .map_err(|e| err(e.to_string()))?;
    let mut rest = text.trim_start_matches('\u{feff}').as_bytes();
    while !rest.is_empty() {
        if rest[0].is_ascii_whitespace() || matches!(rest[0], b',' | b';') {
            rest = &rest[1..];
            continue;
        }
        let ply = game.moves().len() + 1;
        let end = 1 + rest[1..].iter().take_while(|b| b.is_ascii_digit()).count();
        let point = std::str::from_utf8(&rest[..end])
            .ok()
            .and_then(|label| Coord::parse_label(label).ok())
            .ok_or_else(|| err(format!("Invalid coordinate at move {ply}")))?;
        game.play(point)
            .map_err(|e| err(format!("Move {ply}: {e}")))?;
        rest = &rest[end..];
    }
    Ok(game)
}
pub use portable::*;

pub use renju_core::{
    Board, BoardEditor, Cell, Coord, Game, Move, PlayContext, Position, RuleSpec, Stone,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
pub use sgf::{decode_sgf_point, read_legacy_viewer_sgf, read_sgf, write_sgf, write_sgf_standard};
use std::collections::{BTreeMap, BTreeSet};
pub type Extensions = BTreeMap<String, Value>;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordId(pub String);
/// IDs are never reused, including after deletion. JSON uses decimal strings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct NodeId(u64);
impl TryFrom<String> for NodeId {
    type Error = String;
    fn try_from(s: String) -> Result<Self, String> {
        s.parse().map(Self).map_err(|_| "invalid NodeId".into())
    }
}
impl From<NodeId> for String {
    fn from(n: NodeId) -> Self {
        n.0.to_string()
    }
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Metadata {
    pub black: Option<String>,
    pub white: Option<String>,
    pub event: Option<String>,
    pub date: Option<String>,
    pub result: Option<String>,
    pub opening: OpeningInfo,
    #[serde(flatten)]
    pub extensions: Extensions,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OpeningInfo {
    pub name: Option<String>,
    pub swaps: Vec<Value>,
    pub fifth_candidates: Vec<Coord>,
    pub ten_candidates: Vec<Coord>,
    pub selected: Option<Coord>,
    #[serde(flatten)]
    pub extensions: Extensions,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SetupDelta {
    pub black: Vec<Coord>,
    pub white: Vec<Coord>,
    pub clear: Vec<Coord>,
    pub next: Option<Stone>,
    #[serde(flatten)]
    pub extensions: Extensions,
}
impl SetupDelta {
    pub fn validate(&self) -> Result<(), RecordError> {
        let mut seen = BTreeSet::new();
        for &p in self.black.iter().chain(&self.white).chain(&self.clear) {
            if !seen.insert(p) {
                return Err(err("conflicting setup points"));
            }
        }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", deny_unknown_fields)]
pub enum RecordAction {
    Move(Move),
    Setup(SetupDelta),
    Pass(Stone),
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Evaluation {
    pub engine: String,
    pub perspective: Option<Stone>,
    pub unit: String,
    pub value: Value,
    pub raw: Option<String>,
    pub depth: Option<u32>,
    pub nodes: Option<u64>,
    pub time_ms: Option<u64>,
    pub pv: Vec<Move>,
    #[serde(flatten)]
    pub extensions: Extensions,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Candidate {
    pub at: Coord,
    pub label: Option<String>,
    pub evaluations: Vec<Evaluation>,
    #[serde(flatten)]
    pub extensions: Extensions,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NodeAnnotations {
    pub comment: String,
    pub candidates: Vec<Candidate>,
    pub evaluations: Vec<Evaluation>,
    pub tags: Vec<String>,
    pub sgf: BTreeMap<String, Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RecordNode {
    id: NodeId,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
    action: Option<RecordAction>,
    annotations: NodeAnnotations,
    #[serde(flatten)]
    extensions: Extensions,
}
impl RecordNode {
    pub fn id(&self) -> NodeId {
        self.id
    }
    pub fn parent(&self) -> Option<NodeId> {
        self.parent
    }
    pub fn children(&self) -> &[NodeId] {
        &self.children
    }
    pub fn action(&self) -> Option<&RecordAction> {
        self.action.as_ref()
    }
    pub fn annotations(&self) -> &NodeAnnotations {
        &self.annotations
    }
    pub fn extensions(&self) -> &Extensions {
        &self.extensions
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "RawTree", into = "RawTree")]
pub struct MoveTree {
    root: NodeId,
    next: u64,
    nodes: BTreeMap<NodeId, RecordNode>,
    #[serde(flatten)]
    extensions: Extensions,
}
#[derive(Serialize, Deserialize)]
struct RawTree {
    root: NodeId,
    next: NodeId,
    #[serde(deserialize_with = "unique_nodes")]
    nodes: BTreeMap<NodeId, RecordNode>,
    #[serde(flatten)]
    extensions: Extensions,
}
fn unique_nodes<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<BTreeMap<NodeId, RecordNode>, D::Error> {
    struct Visitor;
    impl<'de> serde::de::Visitor<'de> for Visitor {
        type Value = BTreeMap<NodeId, RecordNode>;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("unique node ID map")
        }
        fn visit_map<A: serde::de::MapAccess<'de>>(
            self,
            mut a: A,
        ) -> Result<Self::Value, A::Error> {
            let mut nodes = BTreeMap::new();
            while let Some((id, n)) = a.next_entry()? {
                if nodes.len() >= 100_000 || nodes.insert(id, n).is_some() {
                    return Err(serde::de::Error::custom("duplicate ID or node limit"));
                }
            }
            Ok(nodes)
        }
    }
    d.deserialize_map(Visitor)
}
impl TryFrom<RawTree> for MoveTree {
    type Error = RecordError;
    fn try_from(t: RawTree) -> Result<Self, RecordError> {
        let tree = Self {
            root: t.root,
            next: t.next.0,
            nodes: t.nodes,
            extensions: t.extensions,
        };
        tree.validate()?;
        Ok(tree)
    }
}
impl From<MoveTree> for RawTree {
    fn from(t: MoveTree) -> Self {
        Self {
            root: t.root,
            next: NodeId(t.next),
            nodes: t.nodes,
            extensions: t.extensions,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct RecordError(pub String);
impl std::fmt::Display for RecordError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for RecordError {}
fn err(s: impl Into<String>) -> RecordError {
    RecordError(s.into())
}
impl Default for MoveTree {
    fn default() -> Self {
        let root = NodeId(0);
        let n = RecordNode {
            id: root,
            parent: None,
            children: vec![],
            action: None,
            annotations: NodeAnnotations::default(),
            extensions: Extensions::new(),
        };
        Self {
            root,
            next: 1,
            nodes: BTreeMap::from([(root, n)]),
            extensions: Extensions::new(),
        }
    }
}
impl MoveTree {
    /// Keep IDs monotonic when restoring an editing snapshot.
    pub fn retain_allocator_from(&mut self, newer: &MoveTree) {
        self.next = self.next.max(newer.next);
    }
    pub fn root(&self) -> NodeId {
        self.root
    }
    pub fn node(&self, id: NodeId) -> Result<&RecordNode, RecordError> {
        self.nodes.get(&id).ok_or_else(|| err("missing NodeId"))
    }
    pub fn nodes(&self) -> impl Iterator<Item = &RecordNode> {
        self.nodes.values()
    }
    pub fn append(&mut self, parent: NodeId, action: RecordAction) -> Result<NodeId, RecordError> {
        self.insert(parent, Some(action), NodeAnnotations::default())
    }
    pub fn append_annotation(
        &mut self,
        parent: NodeId,
        a: NodeAnnotations,
    ) -> Result<NodeId, RecordError> {
        self.insert(parent, None, a)
    }
    fn insert(
        &mut self,
        parent: NodeId,
        action: Option<RecordAction>,
        annotations: NodeAnnotations,
    ) -> Result<NodeId, RecordError> {
        self.node(parent)?;
        if self.nodes.len() >= 100_000 {
            return Err(err("tree node limit"));
        }
        if let Some(RecordAction::Setup(s)) = &action {
            s.validate()?
        }
        let next = self
            .next
            .checked_add(1)
            .ok_or_else(|| err("NodeId exhausted"))?;
        let id = NodeId(self.next);
        self.nodes.insert(
            id,
            RecordNode {
                id,
                parent: Some(parent),
                children: vec![],
                action,
                annotations,
                extensions: Extensions::new(),
            },
        );
        self.nodes.get_mut(&parent).unwrap().children.push(id);
        self.next = next;
        Ok(id)
    }
    pub fn annotate(&mut self, id: NodeId, a: NodeAnnotations) -> Result<(), RecordError> {
        self.nodes
            .get_mut(&id)
            .ok_or_else(|| err("missing NodeId"))?
            .annotations = a;
        Ok(())
    }
    pub fn edit_annotations(
        &mut self,
        id: NodeId,
        edit: impl FnOnce(&mut NodeAnnotations),
    ) -> Result<(), RecordError> {
        let n = self
            .nodes
            .get_mut(&id)
            .ok_or_else(|| err("missing NodeId"))?;
        edit(&mut n.annotations);
        Ok(())
    }
    pub fn extensions_mut(&mut self, id: NodeId) -> Result<&mut Extensions, RecordError> {
        Ok(&mut self
            .nodes
            .get_mut(&id)
            .ok_or_else(|| err("missing NodeId"))?
            .extensions)
    }
    pub fn siblings(&self, id: NodeId) -> Result<Vec<NodeId>, RecordError> {
        Ok(match self.node(id)?.parent {
            Some(p) => self
                .node(p)?
                .children
                .iter()
                .copied()
                .filter(|&n| n != id)
                .collect(),
            None => vec![],
        })
    }
    pub fn promote_mainline(&mut self, id: NodeId) -> Result<(), RecordError> {
        let parent = self
            .node(id)?
            .parent
            .ok_or_else(|| err("root has no siblings"))?;
        let children = &mut self.nodes.get_mut(&parent).unwrap().children;
        let i = children.iter().position(|&n| n == id).unwrap();
        children.remove(i);
        children.insert(0, id);
        Ok(())
    }
    pub fn remove_subtree(&mut self, id: NodeId) -> Result<(), RecordError> {
        let p = self
            .node(id)?
            .parent
            .ok_or_else(|| err("cannot delete root"))?;
        let mut stack = vec![id];
        while let Some(n) = stack.pop() {
            stack.extend(self.nodes.remove(&n).unwrap().children)
        }
        self.nodes
            .get_mut(&p)
            .unwrap()
            .children
            .retain(|&n| n != id);
        Ok(())
    }
    pub fn path(&self, id: NodeId) -> Result<Vec<NodeId>, RecordError> {
        let mut path = vec![];
        let mut at = Some(id);
        while let Some(n) = at {
            let node = self.node(n)?;
            path.push(n);
            at = node.parent;
        }
        path.reverse();
        Ok(path)
    }
    pub fn history(&self, id: NodeId) -> Result<Vec<Move>, RecordError> {
        Ok(self
            .path(id)?
            .into_iter()
            .filter_map(|n| match self.nodes[&n].action {
                Some(RecordAction::Move(m)) => Some(m),
                _ => None,
            })
            .collect())
    }
    pub fn validate(&self) -> Result<(), RecordError> {
        let root = self.node(self.root)?;
        if root.parent.is_some() || self.nodes.len() > 100_000 {
            return Err(err("invalid root or tree limit"));
        }
        let mut visited = BTreeSet::new();
        let mut stack = vec![self.root];
        while let Some(id) = stack.pop() {
            if !visited.insert(id) {
                return Err(err("cycle or duplicate child"));
            }
            let n = self.node(id)?;
            if n.id != id || id.0 >= self.next {
                return Err(err("invalid id allocator"));
            }
            if let Some(RecordAction::Setup(s)) = &n.action {
                s.validate()?
            }
            for &child in &n.children {
                if self.node(child)?.parent != Some(id) {
                    return Err(err("parent mismatch"));
                }
                stack.push(child);
            }
        }
        if visited.len() != self.nodes.len() {
            return Err(err("unreachable nodes"));
        }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GameRecord {
    pub id: RecordId,
    pub metadata: Metadata,
    pub initial: Position,
    tree: MoveTree,
    #[serde(flatten)]
    pub extensions: Extensions,
}
impl GameRecord {
    pub fn new(id: RecordId, initial: Position) -> Self {
        Self {
            id,
            initial,
            metadata: Metadata::default(),
            tree: MoveTree::default(),
            extensions: Extensions::new(),
        }
    }
    pub fn tree(&self) -> &MoveTree {
        &self.tree
    }
    pub fn tree_mut(&mut self) -> &mut MoveTree {
        &mut self.tree
    }
    pub fn replay(&self, id: NodeId, policy: ReplayPolicy) -> Result<ReplayReport, RecordError> {
        replay(self, id, policy)
    }

    /// Visit the structural position of each node, including the root, in child order.
    /// Each action is applied once. No normal-game legality diagnostics are produced.
    pub fn visit_positions<E: From<RecordError>>(
        &self,
        mut visit: impl FnMut(NodeId, &Position) -> Result<(), E>,
    ) -> Result<(), E> {
        self.tree.validate()?;
        let mut pending = vec![(self.tree.root(), self.initial.clone())];
        while let Some((id, parent_position)) = pending.pop() {
            let node = self.tree.node(id)?;
            let position = match node.action() {
                Some(action) => structural_position_after(&parent_position, action)?,
                None => parent_position,
            };
            visit(id, &position)?;
            if let Some((&first, siblings)) = node.children().split_first() {
                pending.extend(
                    siblings
                        .iter()
                        .rev()
                        .map(|&child| (child, position.clone())),
                );
                pending.push((first, position));
            }
        }
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ReplayPolicy {
    Structural,
    StrictGame,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ReplayIssue {
    pub node: NodeId,
    pub message: String,
}
#[derive(Clone, Debug)]
pub struct ReplayReport {
    pub game_status: Option<renju_core::MoveEffect>,
    pub position: Position,
    pub history: Vec<Move>,
    pub issues: Vec<ReplayIssue>,
}
pub fn replay(
    r: &GameRecord,
    id: NodeId,
    policy: ReplayPolicy,
) -> Result<ReplayReport, RecordError> {
    let mut p = r.initial.clone();
    let mut history = vec![];
    let mut issues = vec![];
    let mut game = Game::from_position(p.clone()).ok();
    if policy == ReplayPolicy::StrictGame && game.is_none() {
        return Err(err("invalid initial game"));
    }
    if game.is_none() {
        issues.push(ReplayIssue {
            node: r.tree.root(),
            message: "initial position is not a normal game".into(),
        });
    }
    for n in r.tree.path(id)? {
        let Some(a) = r.tree.node(n)?.action() else {
            continue;
        };
        let next = structural_position_after(&p, a)?;
        match a {
            RecordAction::Move(m) => {
                let problem = if m.stone != p.side_to_move() {
                    Some("wrong turn".to_string())
                } else {
                    match game.as_mut() {
                        Some(g) => g.play(m.at).err().map(|e| e.to_string()),
                        None => p
                            .inspect(m.at)
                            .err()
                            .map(|e| e.to_string())
                            .or(Some("non-game setup".into())),
                    }
                };
                if let Some(message) = problem {
                    if policy == ReplayPolicy::StrictGame {
                        return Err(err(format!("node {}: {message}", n.0)));
                    }
                    issues.push(ReplayIssue { node: n, message });
                    game = None;
                }
                history.push(*m);
            }
            RecordAction::Setup(_) => {
                if policy == ReplayPolicy::StrictGame {
                    return Err(err("setup action is not a normal game move"));
                }
                game = Game::from_position(next.clone()).ok();
            }
            RecordAction::Pass(_) => {
                if policy == ReplayPolicy::StrictGame {
                    return Err(err("pass unsupported by core game"));
                }
                issues.push(ReplayIssue {
                    node: n,
                    message: "pass retained; opening legality not checked".into(),
                });
                game = None;
            }
        }
        p = next;
    }
    Ok(ReplayReport {
        game_status: game.as_ref().map(Game::status),
        position: p,
        history,
        issues,
    })
}

fn structural_position_after(p: &Position, action: &RecordAction) -> Result<Position, RecordError> {
    let next = match action {
        RecordAction::Move(m) => {
            let mut editor = BoardEditor::from_board(p.board().clone());
            editor.set(m.at, m.stone.into());
            editor.into_position(m.stone.other(), p.rules(), p.context())
        }
        RecordAction::Setup(s) => {
            s.validate()?;
            let mut editor = BoardEditor::from_board(p.board().clone());
            for &at in &s.clear {
                editor.remove(at);
            }
            for &at in &s.black {
                editor.set(at, Cell::Black);
            }
            for &at in &s.white {
                editor.set(at, Cell::White);
            }
            editor.into_position(s.next.unwrap_or(p.side_to_move()), p.rules(), p.context())
        }
        RecordAction::Pass(color) => {
            Position::new(p.board().clone(), color.other(), p.rules(), p.context())
        }
    };
    Ok(next)
}
/// Cursor never owns or mutates the tree. Deleted IDs produce an error on access.
pub struct TreeCursor {
    at: NodeId,
}
impl TreeCursor {
    pub fn new(tree: &MoveTree) -> Self {
        Self { at: tree.root() }
    }
    pub fn current(&self) -> NodeId {
        self.at
    }
    pub fn seek(&mut self, tree: &MoveTree, id: NodeId) -> Result<(), RecordError> {
        tree.node(id)?;
        self.at = id;
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ExportLoss {
    pub node: Option<NodeId>,
    pub field: String,
    pub reason: String,
}
#[derive(Clone, Debug)]
pub struct ExportReport {
    pub bytes: Vec<u8>,
    pub losses: Vec<ExportLoss>,
}
#[derive(Serialize, Deserialize)]
struct Document {
    #[serde(rename = "schemaVersion")]
    version: u32,
    #[serde(rename = "coordinateSystem")]
    coords: String,
    record: GameRecord,
    #[serde(flatten)]
    extensions: Extensions,
}
pub fn write_json(r: &GameRecord) -> Result<Vec<u8>, RecordError> {
    r.tree.validate()?;
    let bytes = serde_json::to_vec_pretty(&Document {
        version: 1,
        coords: "xy-top-left-0-14".into(),
        record: r.clone(),
        extensions: Extensions::new(),
    })
    .map_err(|e| err(e.to_string()))?;
    if bytes.len() > 64 * 1024 * 1024 {
        return Err(err("JSON size limit"));
    }
    Ok(bytes)
}
pub fn read_json(bytes: &[u8]) -> Result<GameRecord, RecordError> {
    if bytes.len() > 64 * 1024 * 1024 {
        return Err(err("JSON size limit"));
    }
    let d: Document = serde_json::from_slice(bytes).map_err(|e| err(e.to_string()))?;
    if d.version != 1 || d.coords != "xy-top-left-0-14" {
        return Err(err("unsupported JSON schema/coordinates"));
    }
    if !d.extensions.is_empty() {
        return Err(err(
            "unknown document-envelope fields; preserve input rather than drop",
        ));
    }
    d.record.tree.validate()?;
    Ok(d.record)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordFormat {
    SdkJson,
    Sgf,
    LegacyViewerSgf,
}
impl TryFrom<&str> for RecordFormat {
    type Error = RecordError;
    fn try_from(s: &str) -> Result<Self, RecordError> {
        match s {
            "json" => Ok(Self::SdkJson),
            "sgf" => Ok(Self::Sgf),
            "viewer-sgf" => Ok(Self::LegacyViewerSgf),
            _ => Err(err("unsupported record format")),
        }
    }
}
/// Explicit format selection; never guesses LIB/DB or coordinate conventions.
pub fn read_records(bytes: &[u8], format: RecordFormat) -> Result<Vec<GameRecord>, RecordError> {
    match format {
        RecordFormat::SdkJson => Ok(vec![read_json(bytes)?]),
        RecordFormat::Sgf => read_sgf(std::str::from_utf8(bytes).map_err(|e| err(e.to_string()))?),
        RecordFormat::LegacyViewerSgf => {
            read_legacy_viewer_sgf(std::str::from_utf8(bytes).map_err(|e| err(e.to_string()))?)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validator_rejects_unreachable_and_reused_id() {
        let mut t = MoveTree::default();
        let root = t.root();
        let n = t
            .append_annotation(root, NodeAnnotations::default())
            .unwrap();
        t.nodes.get_mut(&root).unwrap().children.clear();
        assert!(t.validate().is_err());
        t.nodes.get_mut(&root).unwrap().children.push(n);
        t.next = n.0;
        assert!(t.validate().is_err());
    }
}
