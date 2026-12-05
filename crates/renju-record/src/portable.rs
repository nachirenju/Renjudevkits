//! Versioned interchange, authored exercises, and an in-memory position index.
use super::*;
use renju_core::{CanonicalKey, ExactKey, Symmetry, canonicalize, exact_key};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceRef {
    pub record_id: RecordId,
    pub node_id: NodeId,
    #[serde(flatten)]
    pub extensions: Extensions,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NumberedPoint {
    pub at: Coord,
    pub number: usize,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PositionPackage {
    pub format: String,
    pub schema_version: u32,
    pub position: Position,
    pub orientation: u8,
    pub source: Option<SourceRef>,
    pub annotations: NodeAnnotations,
    pub move_numbers: Vec<NumberedPoint>,
    pub last_move: Option<Coord>,
    #[serde(flatten)]
    pub extensions: Extensions,
}
impl PositionPackage {
    pub fn new(position: Position) -> Self {
        Self {
            format: "renju-position".into(),
            schema_version: 1,
            position,
            orientation: 0,
            source: None,
            annotations: NodeAnnotations::default(),
            move_numbers: vec![],
            last_move: None,
            extensions: Extensions::new(),
        }
    }
    pub fn validate(&self) -> Result<(), RecordError> {
        if self.format != "renju-position" || self.schema_version != 1 || self.orientation > 7 {
            return Err(err("unsupported position package/version/orientation"));
        }
        if self
            .source
            .as_ref()
            .is_some_and(|s| s.record_id.0.is_empty())
        {
            return Err(err("source recordId required"));
        }
        let mut points = BTreeSet::new();
        let mut numbers = BTreeSet::new();
        for n in &self.move_numbers {
            if n.number == 0
                || n.number > 100_000
                || !points.insert(n.at)
                || !numbers.insert(n.number)
                || self.position.board().get(n.at) == Cell::Empty
            {
                return Err(err("invalid move numbers"));
            }
        }
        if self
            .last_move
            .is_some_and(|p| self.position.board().get(p) == Cell::Empty)
        {
            return Err(err("lastMove is empty"));
        }
        Ok(())
    }
}
pub fn read_position_package(text: &str) -> Result<PositionPackage, RecordError> {
    let p: PositionPackage = read_portable(text)?;
    p.validate()?;
    Ok(p)
}
pub fn write_position_package(p: &PositionPackage) -> Result<String, RecordError> {
    p.validate()?;
    serde_json::to_string_pretty(p).map_err(|e| err(e.to_string()))
}
fn read_portable<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, RecordError> {
    if text.len() > 64 * 1024 * 1024 {
        return Err(err("portable document too large"));
    }
    serde_json::from_str(text).map_err(|e| err(e.to_string()))
}

/// Complete board encoding, not a hash and never a record/node identifier.
pub fn position_key(p: &Position, symmetric: bool) -> String {
    let p = if symmetric {
        canonicalize(p).position
    } else {
        p.clone()
    };
    let rules = match p.rules() {
        RuleSpec::Renju => "renju",
        RuleSpec::Freestyle => "freestyle",
        RuleSpec::ExactFive => "exact-five",
    };
    let side = if p.side_to_move() == Stone::Black {
        "b"
    } else {
        "w"
    };
    format!(
        "rpos1:{rules}:{side}:free:{}",
        p.board()
            .cells()
            .iter()
            .map(|n| char::from(b'0' + n))
            .collect::<String>()
    )
}
pub fn position_from_key(key: &str) -> Result<Position, RecordError> {
    let parts: Vec<_> = key.split(':').collect();
    if parts.len() != 5 || parts[0] != "rpos1" || parts[3] != "free" || parts[4].len() != 225 {
        return Err(err("invalid position key"));
    }
    let rules = match parts[1] {
        "renju" => RuleSpec::Renju,
        "freestyle" => RuleSpec::Freestyle,
        "exact-five" => RuleSpec::ExactFive,
        _ => return Err(err("unknown rule")),
    };
    let side = match parts[2] {
        "b" => Stone::Black,
        "w" => Stone::White,
        _ => return Err(err("unknown side")),
    };
    let cells = parts[4]
        .bytes()
        .map(|b| {
            b.checked_sub(b'0')
                .filter(|v| *v <= 2)
                .ok_or_else(|| err("invalid key cell"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Position::new(
        Board::try_from_cells(&cells).map_err(|e| err(e.to_string()))?,
        side,
        rules,
        PlayContext::FreePlay,
    ))
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum PuzzleGoal {
    FirstMove,
    Sequence,
    ReachPosition {
        target: Box<Position>,
        symmetric: bool,
    },
    Vcf {
        attacker: Stone,
    },
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SolutionEvidence {
    pub author: Option<String>,
    /// authored / vcf / vcfVariations. Search metadata is a declaration, not independently verified.
    pub method: String,
    pub status: String,
    pub max_depth: Option<u32>,
    pub time_limit_ms: Option<u64>,
    #[serde(flatten)]
    pub extensions: Extensions,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Puzzle {
    pub format: String,
    pub schema_version: u32,
    pub id: String,
    pub initial: PositionPackage,
    pub solver: Stone,
    pub goal: PuzzleGoal,
    pub solutions: GameRecord,
    pub accepted_nodes: Vec<NodeId>,
    pub answers_complete: bool,
    pub evidence: SolutionEvidence,
    #[serde(flatten)]
    pub extensions: Extensions,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AnswerStatus {
    Accepted,
    Prefix,
    Mismatch,
    Unknown,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnswerReport {
    pub status: AnswerStatus,
    pub basis: String,
    pub matched_nodes: Vec<NodeId>,
    pub exhaustive: bool,
}
impl Puzzle {
    pub fn validate(&self) -> Result<(), RecordError> {
        self.initial.validate()?;
        self.solutions.tree.validate()?;
        if self.format != "renju-puzzle" || self.schema_version != 1 || self.id.is_empty() {
            return Err(err("unsupported puzzle/version/id"));
        }
        if self.solutions.initial != self.initial.position
            || self.solver != self.initial.position.side_to_move()
        {
            return Err(err("puzzle initial/solver mismatch"));
        }
        match (self.evidence.method.as_str(), self.evidence.status.as_str()) {
            ("authored", "authored")
            | ("vcf", "found")
            | ("vcfVariations", "found")
            | ("vcfVariations", "partial") => {}
            _ => return Err(err("unsupported solution evidence")),
        }
        if self.answers_complete && self.evidence.method != "authored" {
            return Err(err(
                "search results do not certify all valid puzzle answers",
            ));
        }
        if let PuzzleGoal::Vcf { attacker } = self.goal
            && attacker != self.solver
        {
            return Err(err("VCF attacker mismatch"));
        }
        let mut seen = BTreeSet::new();
        for &id in &self.accepted_nodes {
            if !seen.insert(id) {
                return Err(err("duplicate accepted node"));
            }
            let report = self.solutions.replay(id, ReplayPolicy::StrictGame)?;
            if report.history.is_empty()
                || matches!(self.goal, PuzzleGoal::FirstMove) && report.history.len() != 1
            {
                return Err(err("invalid accepted answer length"));
            }
            if let PuzzleGoal::ReachPosition {
                ref target,
                symmetric,
            } = self.goal
                && position_key(&report.position, symmetric) != position_key(target, symmetric)
            {
                return Err(err("accepted node does not reach target"));
            }
        }
        // Every branch is an explicit legal move/annotation path. Setup/pass are separate research actions.
        for n in self.solutions.tree.nodes() {
            if matches!(
                n.action(),
                Some(RecordAction::Setup(_) | RecordAction::Pass(_))
            ) {
                return Err(err("solutions support moves/annotations only"));
            }
        }
        Ok(())
    }
    /// Input moves are explicit colors in the displayed orientation; invert with core D4.
    pub fn check_answer(
        &self,
        moves: &[Move],
        orientation: u8,
    ) -> Result<AnswerReport, RecordError> {
        self.validate()?;
        let symmetry = *Symmetry::ALL
            .get(orientation as usize)
            .ok_or_else(|| err("invalid orientation"))?;
        let moves: Vec<Move> = moves
            .iter()
            .map(|m| Move {
                at: symmetry.inverse().apply(m.at),
                stone: m.stone,
            })
            .collect();
        let mut game =
            Game::from_position(self.initial.position.clone()).map_err(|e| err(e.to_string()))?;
        for m in &moves {
            if m.stone != game.position().side_to_move() {
                return Err(err("answer turn mismatch"));
            }
            game.play(m.at).map_err(|e| err(e.to_string()))?;
        }
        if let PuzzleGoal::ReachPosition {
            ref target,
            symmetric,
        } = self.goal
            && position_key(game.position(), symmetric) == position_key(target, symmetric)
        {
            return Ok(AnswerReport {
                status: AnswerStatus::Accepted,
                basis: "targetPosition".into(),
                matched_nodes: vec![],
                exhaustive: self.answers_complete,
            });
        }
        let mut matched = vec![];
        let mut accepted = false;
        for &id in &self.accepted_nodes {
            let path = self.solutions.replay(id, ReplayPolicy::StrictGame)?.history;
            if path.starts_with(&moves) {
                matched.push(id);
                accepted |= path.len() == moves.len();
            }
        }
        let status = if accepted {
            AnswerStatus::Accepted
        } else if !matched.is_empty() {
            AnswerStatus::Prefix
        } else if self.answers_complete {
            AnswerStatus::Mismatch
        } else {
            AnswerStatus::Unknown
        };
        Ok(AnswerReport {
            status,
            basis: "registeredLine".into(),
            matched_nodes: matched,
            exhaustive: self.answers_complete,
        })
    }
}
pub fn read_puzzle(text: &str) -> Result<Puzzle, RecordError> {
    let p: Puzzle = read_portable(text)?;
    p.validate()?;
    Ok(p)
}
pub fn write_puzzle(p: &Puzzle) -> Result<String, RecordError> {
    p.validate()?;
    serde_json::to_string_pretty(p).map_err(|e| err(e.to_string()))
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PositionMatch {
    pub source: SourceRef,
    pub position: Position,
    pub annotations: NodeAnnotations,
    pub to_query: u8,
}
#[derive(Clone, Default)]
pub struct PositionIndex {
    entries: Vec<(SourceRef, Position, NodeAnnotations)>,
    exact: HashMap<ExactKey, Vec<usize>>,
    canonical: HashMap<CanonicalKey, Vec<usize>>,
}
impl PositionIndex {
    pub fn remove_record(&mut self, id: &RecordId) -> bool {
        let old = self.entries.len();
        self.entries.retain(|(s, _, _)| s.record_id != *id);
        if self.entries.len() == old {
            return false;
        }
        self.exact.clear();
        self.canonical.clear();
        for (i, (_, p, _)) in self.entries.iter().enumerate() {
            self.exact.entry(exact_key(p)).or_default().push(i);
            self.canonical
                .entry(canonicalize(p).key)
                .or_default()
                .push(i);
        }
        true
    }
    pub fn replace_record(&mut self, record: &GameRecord) -> Result<(), RecordError> {
        let mut trial = self.clone();
        trial.remove_record(&record.id);
        trial.insert_record(record)?;
        *self = trial;
        Ok(())
    }
    pub fn insert_record(&mut self, r: &GameRecord) -> Result<(), RecordError> {
        if self.entries.iter().any(|(s, _, _)| s.record_id == r.id) {
            return Err(err("record already indexed"));
        }
        r.tree.validate()?;
        if self.entries.len() + r.tree.nodes.len() > 100_000 {
            return Err(err("position index limit"));
        }
        let entries = r
            .tree
            .nodes()
            .map(|n| {
                Ok((
                    SourceRef {
                        record_id: r.id.clone(),
                        node_id: n.id(),
                        extensions: Extensions::new(),
                    },
                    r.replay(n.id(), ReplayPolicy::Structural)?.position,
                    n.annotations().clone(),
                ))
            })
            .collect::<Result<Vec<_>, RecordError>>()?;
        for entry in entries {
            let i = self.entries.len();
            self.exact.entry(exact_key(&entry.1)).or_default().push(i);
            self.canonical
                .entry(canonicalize(&entry.1).key)
                .or_default()
                .push(i);
            self.entries.push(entry)
        }
        Ok(())
    }
    pub fn search(&self, p: &Position, symmetric: bool) -> Vec<PositionMatch> {
        let hits = if symmetric {
            self.canonical.get(&canonicalize(p).key)
        } else {
            self.exact.get(&exact_key(p))
        };
        hits.into_iter()
            .flatten()
            .map(|&i| {
                let (source, position, annotations) = &self.entries[i];
                let to_query = if symmetric {
                    Symmetry::ALL
                        .iter()
                        .position(|s| s.board(position.board()) == *p.board())
                        .unwrap() as u8
                } else {
                    0
                };
                PositionMatch {
                    source: source.clone(),
                    position: position.clone(),
                    annotations: annotations.clone(),
                    to_query,
                }
            })
            .collect()
    }
}
