//! Shared Rust state machine for browser WASM and native Tauri transports.
use renju_core::{MoveEffect, Symmetry};
use renju_record::*;
pub use renju_tactics::{AnalysisKind, AnalysisReport, AnalysisStatus, SearchOptions, VcfMode};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::{Arc, atomic::AtomicBool};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AnalysisRequest {
    pub revision: String,
    pub position: Position,
    pub kind: AnalysisKind,
    pub options: SearchOptions,
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RevisionAnalysis {
    pub revision: String,
    #[serde(flatten)]
    pub result: AnalysisReport,
}
#[derive(Serialize, Deserialize)]
pub struct AnalysisResponse {
    pub ok: bool,
    pub report: Option<RevisionAnalysis>,
    pub error: Option<String>,
}
/// Standalone analysis transport, shared by the browser worker and native job.
pub fn analyze_json(input: &str, cancel: Arc<AtomicBool>) -> String {
    let outcome = (|| {
        if input.len() > 1024 * 1024 {
            return Err("analysis request too large".to_owned());
        }
        let request: AnalysisRequest = serde_json::from_str(input).map_err(|e| e.to_string())?;
        request
            .revision
            .parse::<u64>()
            .map_err(|_| "invalid revision".to_owned())?;
        analyze_request(request, cancel)
    })();
    analysis_response_json(outcome)
}

fn analyze_request(
    request: AnalysisRequest,
    cancel: Arc<AtomicBool>,
) -> Result<RevisionAnalysis, String> {
    let result = renju_tactics::analyze(&request.position, request.kind, &request.options, cancel)?;
    Ok(RevisionAnalysis {
        revision: request.revision,
        result,
    })
}

fn analysis_response_json(outcome: Result<RevisionAnalysis, String>) -> String {
    serde_json::to_string(&match outcome {
        Ok(report) => AnalysisResponse {
            ok: true,
            report: Some(report),
            error: None,
        },
        Err(error) => AnalysisResponse {
            ok: false,
            report: None,
            error: Some(error),
        },
    })
    .expect("finite analysis data")
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(
    tag = "command",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum Command {
    ExportPosition {
        orientation: u8,
    },
    ImportPosition {
        text: String,
        record_id: String,
    },
    ValidatePuzzle {
        text: String,
    },
    CheckPuzzleAnswer {
        text: String,
        moves: Vec<Move>,
        orientation: u8,
    },
    SearchRecords {
        records: Vec<GameRecord>,
        symmetric: bool,
    },
    CaptureDocument,
    RestoreDocument {
        text: String,
    },
    MarkSaved {
        saved_revision: String,
    },
    GetEditingState,
    EditUndo,
    EditRedo,
    CreateGame {
        initial: Option<Position>,
    },
    CreateRecord {
        initial: Option<Position>,
        record_id: String,
    },
    ConvertToRecord {
        record_id: String,
    },
    LoadJson {
        text: String,
    },
    LoadNotation {
        text: String,
    },
    LoadSgf {
        text: String,
        legacy: bool,
        index: usize,
        #[serde(default)]
        mainline_end: bool,
    },
    ExportJson,
    ExportSgf {
        standard: bool,
    },
    Play {
        at: Coord,
    },
    Undo,
    Redo,
    SetSetupStone {
        at: Coord,
        cell: u8,
        next: Option<Stone>,
    },
    InspectMove {
        at: Coord,
    },
    GetForbiddenPoints,
    GetPatterns,
    GetSnapshot,
    SelectNode {
        node: String,
        strict: bool,
    },
    AppendVariation {
        parent: String,
        action: Option<RecordAction>,
    },
    RemoveVariation {
        node: String,
    },
    PromoteMainline {
        node: String,
    },
    UpdateAnnotation {
        node: String,
        patch: AnnotationPatch,
    },
    GetRecordTree,
    GetGeometry,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AnnotationPatch {
    pub comment: Option<String>,
    pub candidates: Option<Vec<Candidate>>,
    pub evaluations: Option<Vec<Evaluation>>,
    pub tags: Option<Vec<String>>,
    pub sgf: Option<BTreeMap<String, Vec<String>>>,
    pub extensions: Option<Extensions>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub revision: Option<String>,
    pub operation: Command,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Marker {
    pub at: Coord,
    pub text: String,
    pub color: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Arrow {
    pub from: Coord,
    pub to: Coord,
    pub color: Option<String>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BoardAnnotations {
    pub markers: Vec<Marker>,
    pub arrows: Vec<Arrow>,
}
#[derive(Clone, Debug, Serialize)]
pub struct Diagnostic {
    pub node: String,
    pub message: String,
}
#[derive(Clone, Debug, Serialize)]
pub struct MoveNumber {
    pub at: Coord,
    pub number: usize,
}
#[derive(Clone, Debug, Serialize)]
pub struct ForbiddenPoint {
    pub at: Coord,
    pub reason: String,
}
#[derive(Clone, Debug, Serialize)]
pub struct Capabilities {
    pub play: bool,
    pub setup: bool,
    pub undo: bool,
    pub redo: bool,
    pub record: bool,
}
#[derive(Clone, Debug, Serialize)]
pub struct Snapshot {
    pub revision: String,
    pub mode: String,
    pub position: Position,
    pub cells: Vec<u8>,
    pub side: Stone,
    pub last_move: Option<Coord>,
    pub move_numbers: Vec<MoveNumber>,
    pub forbidden: Vec<ForbiddenPoint>,
    pub candidates: Vec<Candidate>,
    pub markers: Vec<Marker>,
    pub arrows: Vec<Arrow>,
    pub annotations: NodeAnnotations,
    pub record_id: Option<String>,
    pub node_id: Option<String>,
    pub status: Option<MoveEffect>,
    pub capabilities: Capabilities,
    pub diagnostics: Vec<Diagnostic>,
}
#[derive(Serialize)]
pub struct Response {
    pub ok: bool,
    pub snapshot: Option<Snapshot>,
    pub data: Value,
    pub error: Option<String>,
}
#[derive(Clone)]
enum Model {
    Game(Game),
    Record {
        record: GameRecord,
        node: NodeId,
        future: Vec<NodeId>,
    },
}
#[derive(Clone)]
pub struct Session {
    revision: u64,
    model: Model,
    edit_past: Vec<Arc<Model>>,
    edit_future: Vec<Arc<Model>>,
    saved_document: Option<String>,
    document_extensions: Extensions,
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WorkDocument {
    format: String,
    schema_version: u32,
    mode: String,
    record: GameRecord,
    cursor: NodeId,
    future: Vec<NodeId>,
    #[serde(flatten)]
    extensions: Extensions,
}
fn initial() -> Position {
    Position::new(
        Board::empty(),
        Stone::Black,
        RuleSpec::Renju,
        PlayContext::FreePlay,
    )
}
fn failure(e: impl ToString) -> String {
    e.to_string()
}
fn node(s: &str) -> Result<NodeId, String> {
    NodeId::try_from(s.to_owned())
}
impl Default for Session {
    fn default() -> Self {
        Self {
            revision: 0,
            model: Model::Game(Game::from_position(initial()).unwrap()),
            edit_past: vec![],
            edit_future: vec![],
            saved_document: None,
            document_extensions: Extensions::new(),
        }
    }
}
impl Session {
    fn imported_package(&self) -> Option<PositionPackage> {
        if let Model::Record { record, node, .. } = &self.model
            && *node == record.tree().root()
        {
            return record
                .extensions
                .get("sdkPositionPackage")
                .and_then(|v| serde_json::from_value(v.clone()).ok())
                .filter(|p: &PositionPackage| {
                    p.validate().is_ok()
                        && p.position == record.initial
                        && record
                            .tree()
                            .node(*node)
                            .is_ok_and(|n| n.action().is_none())
                });
        }
        None
    }
    fn game_record(game: &Game) -> Result<(GameRecord, NodeId), String> {
        let applied = game.moves().len();
        let mut full = game.clone();
        while full.redo().is_some() {}
        let mut record = GameRecord::new(
            RecordId("session-game".into()),
            full.initial_position().clone(),
        );
        let mut parent = record.tree().root();
        let mut cursor = parent;
        for (i, &m) in full.moves().iter().enumerate() {
            parent = record
                .tree_mut()
                .append(parent, RecordAction::Move(m))
                .map_err(failure)?;
            if i + 1 == applied {
                cursor = parent;
            }
        }
        Ok((record, cursor))
    }
    fn document_text(&self) -> Result<String, String> {
        let (mode, record, cursor, future) = match &self.model {
            Model::Game(game) => {
                let (record, cursor) = Self::game_record(game)?;
                ("game", record, cursor, vec![])
            }
            Model::Record {
                record,
                node,
                future,
            } => ("record", record.clone(), *node, future.clone()),
        };
        serde_json::to_string(&WorkDocument {
            format: "renju-workspace".into(),
            schema_version: 1,
            mode: mode.into(),
            record,
            cursor,
            future,
            extensions: self.document_extensions.clone(),
        })
        .map_err(failure)
    }
    fn restore_document(&mut self, text: &str) -> Result<(), String> {
        if text.len() > 64 * 1024 * 1024 {
            return Err("document too large".into());
        }
        let doc: WorkDocument = serde_json::from_str(text).map_err(failure)?;
        if doc.format != "renju-workspace" || doc.schema_version != 1 {
            return Err("unsupported document/version".into());
        }
        doc.record.tree().validate().map_err(failure)?;
        doc.record.tree().node(doc.cursor).map_err(failure)?;
        let mut parent = doc.cursor;
        for &n in doc.future.iter().rev() {
            if doc.record.tree().node(n).map_err(failure)?.parent() != Some(parent) {
                return Err("invalid redo path".into());
            }
            parent = n;
        }
        self.model = match doc.mode.as_str() {
            "record" => Model::Record {
                record: doc.record,
                node: doc.cursor,
                future: doc.future,
            },
            "game" => {
                if !doc.future.is_empty()
                    || doc.record.tree().nodes().any(|n| n.children().len() > 1)
                {
                    return Err("invalid game document".into());
                }
                let leaf = doc
                    .record
                    .tree()
                    .nodes()
                    .find(|n| n.children().is_empty())
                    .ok_or("missing leaf")?
                    .id();
                let full = doc
                    .record
                    .replay(leaf, ReplayPolicy::StrictGame)
                    .map_err(failure)?;
                let applied = doc
                    .record
                    .replay(doc.cursor, ReplayPolicy::StrictGame)
                    .map_err(failure)?
                    .history
                    .len();
                let mut game = Game::from_position(doc.record.initial.clone()).map_err(failure)?;
                for m in &full.history {
                    if m.stone != game.position().side_to_move() {
                        return Err("game turn mismatch".into());
                    }
                    game.play(m.at).map_err(failure)?;
                }
                for _ in applied..full.history.len() {
                    game.undo();
                }
                // Reject game-only payloads that would discard annotations, extensions or non-move nodes.
                if Self::game_record(&game)?.0 != doc.record {
                    return Err(
                        "noncanonical game document; use record mode to preserve annotations"
                            .into(),
                    );
                }
                Model::Game(game)
            }
            _ => return Err("unknown document mode".into()),
        };
        self.document_extensions = doc.extensions;
        Ok(())
    }
    fn trim_edits(&mut self) {
        while self.edit_past.len() > 32 {
            self.edit_past.remove(0);
        }
        let mut budget = 16 * 1024 * 1024usize;
        let mut keep = 0;
        for model in self.edit_past.iter().rev() {
            let size = match model.as_ref() {
                Model::Record { record, .. } => serde_json::to_vec(record)
                    .map(|v| v.len())
                    .unwrap_or(usize::MAX),
                Model::Game(g) => g.moves().len() * 32,
            };
            if size > budget {
                break;
            }
            budget -= size;
            keep += 1;
        }
        let drop = self.edit_past.len() - keep;
        self.edit_past.drain(..drop);
    }
    pub fn execute_json(&mut self, input: &str) -> String {
        let response = if input.len() > 64 * 1024 * 1024 {
            self.error("request too large")
        } else {
            match serde_json::from_str::<Request>(input) {
                Ok(r) => self.execute(r),
                Err(e) => self.error(format!("invalid request: {e}")),
            }
        };
        serde_json::to_string(&response).expect("finite DTO values")
    }
    fn error(&self, message: impl Into<String>) -> Response {
        Response {
            ok: false,
            snapshot: self.snapshot().ok(),
            data: Value::Null,
            error: Some(message.into()),
        }
    }
    pub fn execute(&mut self, request: Request) -> Response {
        if request
            .revision
            .as_deref()
            .is_some_and(|r| r != self.revision.to_string())
        {
            return self.error("stale revision");
        }
        let reset = matches!(
            &request.operation,
            Command::CreateGame { .. }
                | Command::CreateRecord { .. }
                | Command::ConvertToRecord { .. }
                | Command::LoadJson { .. }
                | Command::LoadSgf { .. }
                | Command::LoadNotation { .. }
                | Command::ImportPosition { .. }
                | Command::RestoreDocument { .. }
        );
        let edit = matches!(&self.model, Model::Record { .. })
            && matches!(
                &request.operation,
                Command::Play { .. }
                    | Command::SetSetupStone { .. }
                    | Command::AppendVariation { .. }
                    | Command::RemoveVariation { .. }
                    | Command::PromoteMainline { .. }
                    | Command::UpdateAnnotation { .. }
            );
        let restoring = matches!(&request.operation, Command::RestoreDocument { .. });
        let mut trial = self.clone();
        match trial.apply(request.operation) {
            Ok((data, changed)) => {
                if changed {
                    if reset {
                        trial.edit_past.clear();
                        trial.edit_future.clear();
                        if !restoring {
                            trial.document_extensions.clear();
                        }
                    } else if edit {
                        trial.edit_past.push(Arc::new(self.model.clone()));
                        trial.edit_future.clear();
                        trial.trim_edits();
                    }
                    let Some(next) = trial.revision.checked_add(1) else {
                        return self.error("revision exhausted");
                    };
                    trial.revision = next;
                }
                match trial.snapshot() {
                    Ok(snapshot) => {
                        *self = trial;
                        Response {
                            ok: true,
                            snapshot: Some(snapshot),
                            data,
                            error: None,
                        }
                    }
                    Err(e) => self.error(e),
                }
            }
            Err(e) => self.error(e),
        }
    }
    fn position(&self) -> Result<Position, String> {
        match &self.model {
            Model::Game(g) => Ok(g.position().clone()),
            Model::Record { record, node, .. } => record
                .replay(*node, ReplayPolicy::Structural)
                .map(|r| r.position)
                .map_err(failure),
        }
    }
    fn record_mut(&mut self) -> Result<(&mut GameRecord, &mut NodeId, &mut Vec<NodeId>), String> {
        match &mut self.model {
            Model::Record {
                record,
                node,
                future,
            } => Ok((record, node, future)),
            _ => Err("record editing requires createRecord; game history is separate".into()),
        }
    }
    fn apply(&mut self, command: Command) -> Result<(Value, bool), String> {
        match command {
            Command::ExportPosition { orientation } => {
                let snapshot = self.snapshot()?;
                let imported = self.imported_package();
                let mut package = imported
                    .clone()
                    .unwrap_or_else(|| PositionPackage::new(snapshot.position.clone()));
                package.position = snapshot.position;
                package.orientation = orientation;
                package.annotations = snapshot.annotations;
                if imported.is_none() {
                    package.source = match (snapshot.record_id, snapshot.node_id) {
                        (Some(record), Some(id)) => Some(SourceRef {
                            record_id: RecordId(record),
                            node_id: node(&id)?,
                            extensions: Extensions::new(),
                        }),
                        _ => None,
                    };
                }
                package.move_numbers = snapshot
                    .move_numbers
                    .into_iter()
                    .map(|n| NumberedPoint {
                        at: n.at,
                        number: n.number,
                    })
                    .collect();
                package.last_move = snapshot.last_move;
                let text = write_position_package(&package).map_err(failure)?;
                return Ok((
                    json!({"text":text,"exactKey":position_key(&package.position,false),"canonicalKey":position_key(&package.position,true)}),
                    false,
                ));
            }
            Command::ImportPosition { text, record_id } => {
                let package = read_position_package(&text).map_err(failure)?;
                if record_id.is_empty() {
                    return Err("recordId required".into());
                }
                let mut record = GameRecord::new(RecordId(record_id), package.position.clone());
                let node = record.tree().root();
                record
                    .tree_mut()
                    .annotate(node, package.annotations.clone())
                    .map_err(failure)?;
                record.extensions.insert(
                    "sdkPositionPackage".into(),
                    serde_json::to_value(&package).map_err(failure)?,
                );
                self.model = Model::Record {
                    record,
                    node,
                    future: vec![],
                };
                return Ok((serde_json::to_value(package).map_err(failure)?, true));
            }
            Command::ValidatePuzzle { text } => {
                let p = read_puzzle(&text).map_err(failure)?;
                return Ok((serde_json::to_value(p).map_err(failure)?, false));
            }
            Command::CheckPuzzleAnswer {
                text,
                moves,
                orientation,
            } => {
                let p = read_puzzle(&text).map_err(failure)?;
                return Ok((
                    serde_json::to_value(p.check_answer(&moves, orientation).map_err(failure)?)
                        .map_err(failure)?,
                    false,
                ));
            }
            Command::SearchRecords { records, symmetric } => {
                let mut index = PositionIndex::default();
                for r in &records {
                    index.insert_record(r).map_err(failure)?;
                }
                return Ok((
                    serde_json::to_value(index.search(&self.position()?, symmetric))
                        .map_err(failure)?,
                    false,
                ));
            }
            Command::CaptureDocument => {
                return Ok((
                    json!({"text":self.document_text()?,"revision":self.revision.to_string()}),
                    false,
                ));
            }
            Command::RestoreDocument { text } => {
                self.restore_document(&text)?;
                self.saved_document = Some(self.document_text()?);
            }
            Command::MarkSaved { saved_revision } => {
                if saved_revision != self.revision.to_string() {
                    return Err("save completed for an older revision".into());
                }
                self.saved_document = Some(self.document_text()?);
                return Ok((Value::Null, false));
            }
            Command::GetEditingState => {
                return Ok((
                    json!({"canUndo":!self.edit_past.is_empty(),"canRedo":!self.edit_future.is_empty(),"dirty":self.saved_document.as_ref()!=Some(&self.document_text()?)}),
                    false,
                ));
            }
            Command::EditUndo | Command::EditRedo => {
                let undo = matches!(command, Command::EditUndo);
                let from = if undo {
                    &mut self.edit_past
                } else {
                    &mut self.edit_future
                };
                let mut restored = (*from.pop().ok_or("no editing history")?).clone();
                if let (Model::Record { record: old, .. }, Model::Record { record: new, .. }) =
                    (&self.model, &mut restored)
                {
                    new.tree_mut().retain_allocator_from(old.tree());
                }
                let previous = Arc::new(std::mem::replace(&mut self.model, restored));
                if undo {
                    self.edit_future.push(previous)
                } else {
                    self.edit_past.push(previous)
                }
            }
            Command::CreateGame { initial: p } => {
                self.model =
                    Model::Game(Game::from_position(p.unwrap_or_else(initial)).map_err(failure)?);
            }
            Command::CreateRecord {
                initial: p,
                record_id,
            } => {
                if record_id.is_empty() {
                    return Err("recordId required".into());
                }
                let record = GameRecord::new(RecordId(record_id), p.unwrap_or_else(initial));
                let node = record.tree().root();
                self.model = Model::Record {
                    record,
                    node,
                    future: vec![],
                };
            }
            Command::ConvertToRecord { record_id } => {
                if record_id.is_empty() {
                    return Err("recordId required".into());
                }
                let Model::Game(game) = &self.model else {
                    return Err("already a record".into());
                };
                let applied = game.moves().len();
                let mut full = game.clone();
                while full.redo().is_some() {}
                let mut record =
                    GameRecord::new(RecordId(record_id), full.initial_position().clone());
                let mut parent = record.tree().root();
                let mut selected = parent;
                for (index, &m) in full.moves().iter().enumerate() {
                    parent = record
                        .tree_mut()
                        .append(parent, RecordAction::Move(m))
                        .map_err(failure)?;
                    if index + 1 == applied {
                        selected = parent;
                    }
                }
                self.model = Model::Record {
                    record,
                    node: selected,
                    future: vec![],
                };
            }
            Command::LoadJson { text } => {
                let record = read_json(text.as_bytes()).map_err(failure)?;
                let node = record.tree().root();
                self.model = Model::Record {
                    record,
                    node,
                    future: vec![],
                };
            }
            Command::LoadNotation { text } => {
                self.model = Model::Game(read_notation(&text).map_err(failure)?);
            }
            Command::LoadSgf {
                text,
                legacy,
                index,
                mainline_end,
            } => {
                let records = if legacy {
                    read_legacy_viewer_sgf(&text)
                } else {
                    read_sgf(&text)
                }
                .map_err(failure)?;
                let record = records
                    .get(index)
                    .ok_or("SGF collection index out of bounds")?
                    .clone();
                let mut node = record.tree().root();
                if mainline_end {
                    while let Some(&child) = record
                        .tree()
                        .node(node)
                        .map_err(failure)?
                        .children()
                        .first()
                    {
                        node = child;
                    }
                }
                self.model = Model::Record {
                    record,
                    node,
                    future: vec![],
                };
            }
            Command::GetSnapshot => return Ok((Value::Null, false)),
            Command::GetPatterns => {
                return Ok((
                    json!({"revision":self.revision.to_string(),"patterns":self.position()?.detect_patterns()}),
                    false,
                ));
            }
            Command::GetGeometry => return Ok((geometry(), false)),
            Command::GetForbiddenPoints => {
                return Ok((
                    serde_json::to_value(self.snapshot()?.forbidden).map_err(failure)?,
                    false,
                ));
            }
            Command::InspectMove { at } => {
                if self
                    .snapshot()?
                    .status
                    .is_some_and(|s| s != MoveEffect::Continue)
                {
                    return Ok((json!({"legal":false,"reason":"game is over"}), false));
                }
                let p = self.position()?;
                return Ok((
                    match p.inspect(at) {
                        Ok(effect) => json!({"legal":true,"effect":effect}),
                        Err(e) => json!({"legal":false,"reason":e.to_string()}),
                    },
                    false,
                ));
            }
            Command::ExportJson | Command::ExportSgf { .. } => {
                let record = match &self.model {
                    Model::Record { record, .. } => record.clone(),
                    Model::Game(g) => {
                        let mut r = GameRecord::new(
                            RecordId("game-export".into()),
                            g.initial_position().clone(),
                        );
                        let mut parent = r.tree().root();
                        for &m in g.moves() {
                            parent = r
                                .tree_mut()
                                .append(parent, RecordAction::Move(m))
                                .map_err(failure)?;
                        }
                        r
                    }
                };
                let report = match command {
                    Command::ExportJson => ExportReport {
                        bytes: write_json(&record).map_err(failure)?,
                        losses: vec![],
                    },
                    Command::ExportSgf { standard: true } => {
                        write_sgf_standard(&record).map_err(failure)?
                    }
                    _ => write_sgf(&record).map_err(failure)?,
                };
                return Ok((
                    json!({"text":String::from_utf8(report.bytes).map_err(failure)?,"losses":report.losses.iter().map(|l|json!({"node":l.node.map(String::from),"field":l.field,"reason":l.reason})).collect::<Vec<_>>()}),
                    false,
                ));
            }
            Command::GetRecordTree => {
                let (r, _, _) = self.record_mut()?;
                return Ok((serde_json::to_value(r).map_err(failure)?, false));
            }
            Command::Play { at } => match &mut self.model {
                Model::Game(g) => {
                    g.play(at).map_err(failure)?;
                }
                Model::Record {
                    record,
                    node,
                    future,
                } => {
                    let p = record
                        .replay(*node, ReplayPolicy::Structural)
                        .map_err(failure)?
                        .position;
                    let mut g = Game::from_position(p.clone()).map_err(failure)?;
                    g.play(at).map_err(failure)?;
                    *node = record
                        .tree_mut()
                        .append(
                            *node,
                            RecordAction::Move(Move {
                                at,
                                stone: p.side_to_move(),
                            }),
                        )
                        .map_err(failure)?;
                    future.clear();
                }
            },
            Command::Undo => match &mut self.model {
                Model::Game(g) => {
                    g.undo().ok_or("nothing to undo")?;
                }
                Model::Record {
                    record,
                    node,
                    future,
                } => {
                    let parent = record
                        .tree()
                        .node(*node)
                        .map_err(failure)?
                        .parent()
                        .ok_or("at root")?;
                    future.push(*node);
                    *node = parent;
                }
            },
            Command::Redo => match &mut self.model {
                Model::Game(g) => {
                    g.redo().ok_or("nothing to redo")?;
                }
                Model::Record {
                    record,
                    node,
                    future,
                } => {
                    let next = future
                        .pop()
                        .or_else(|| record.tree().node(*node).ok()?.children().first().copied())
                        .ok_or("no continuation")?;
                    if record.tree().node(next).map_err(failure)?.parent() != Some(*node) {
                        return Err("redo branch no longer exists".into());
                    }
                    *node = next;
                }
            },
            Command::SetSetupStone { at, cell, next } => {
                let (r, n, future) = self.record_mut()?;
                let mut s = SetupDelta {
                    next,
                    ..Default::default()
                };
                match cell {
                    0 => s.clear.push(at),
                    1 => s.black.push(at),
                    2 => s.white.push(at),
                    _ => return Err("invalid cell value".into()),
                }
                *n = r
                    .tree_mut()
                    .append(*n, RecordAction::Setup(s))
                    .map_err(failure)?;
                future.clear();
            }
            Command::SelectNode { node: n, strict } => {
                let (r, current, future) = self.record_mut()?;
                let n = node(&n)?;
                r.replay(
                    n,
                    if strict {
                        ReplayPolicy::StrictGame
                    } else {
                        ReplayPolicy::Structural
                    },
                )
                .map_err(failure)?;
                *current = n;
                future.clear();
            }
            Command::AppendVariation { parent, action } => {
                let (r, n, future) = self.record_mut()?;
                let p = node(&parent)?;
                *n = if let Some(a) = action {
                    r.tree_mut().append(p, a)
                } else {
                    r.tree_mut()
                        .append_annotation(p, NodeAnnotations::default())
                }
                .map_err(failure)?;
                future.clear();
            }
            Command::RemoveVariation { node: n } => {
                let (r, current, future) = self.record_mut()?;
                let n = node(&n)?;
                let parent = r
                    .tree()
                    .node(n)
                    .map_err(failure)?
                    .parent()
                    .ok_or("cannot delete root")?;
                let affected = r.tree().path(*current).map_err(failure)?.contains(&n);
                r.tree_mut().remove_subtree(n).map_err(failure)?;
                if affected {
                    *current = parent;
                }
                future.clear();
            }
            Command::PromoteMainline { node: n } => {
                let (r, _, _) = self.record_mut()?;
                r.tree_mut().promote_mainline(node(&n)?).map_err(failure)?;
            }
            Command::UpdateAnnotation { node: n, patch } => {
                let (r, _, _) = self.record_mut()?;
                r.tree_mut()
                    .edit_annotations(node(&n)?, |a| {
                        if let Some(v) = patch.comment {
                            a.comment = v
                        }
                        if let Some(v) = patch.candidates {
                            a.candidates = v
                        }
                        if let Some(v) = patch.evaluations {
                            a.evaluations = v
                        }
                        if let Some(v) = patch.tags {
                            a.tags = v
                        }
                        if let Some(v) = patch.sgf {
                            a.sgf = v
                        }
                        if let Some(v) = patch.extensions {
                            a.extensions.extend(v)
                        }
                    })
                    .map_err(failure)?;
            }
        }
        Ok((Value::Null, true))
    }
    /// Search the current position with the default VCF limits.
    pub fn find_vcf_json(&self) -> String {
        let outcome = self.snapshot().and_then(|snapshot| {
            analyze_request(
                AnalysisRequest {
                    revision: snapshot.revision,
                    position: snapshot.position,
                    kind: AnalysisKind::Vcf,
                    options: SearchOptions::default(),
                },
                Default::default(),
            )
        });
        analysis_response_json(outcome)
    }

    pub fn snapshot(&self) -> Result<Snapshot, String> {
        let (
            p,
            mode,
            history,
            status,
            record_id,
            node_id,
            annotations,
            mut diagnostics,
            undo,
            redo,
        ) = match &self.model {
            Model::Game(g) => (
                g.position().clone(),
                "game",
                g.moves().to_vec(),
                Some(g.status()),
                None,
                None,
                NodeAnnotations::default(),
                vec![],
                !g.moves().is_empty(),
                g.can_redo(),
            ),
            Model::Record {
                record,
                node,
                future,
            } => {
                let report = record
                    .replay(*node, ReplayPolicy::Structural)
                    .map_err(failure)?;
                let n = record.tree().node(*node).map_err(failure)?;
                (
                    report.position,
                    "record",
                    report.history,
                    report.game_status,
                    Some(record.id.0.clone()),
                    Some(String::from(*node)),
                    n.annotations().clone(),
                    report
                        .issues
                        .into_iter()
                        .map(|i| Diagnostic {
                            node: String::from(i.node),
                            message: i.message,
                        })
                        .collect(),
                    n.parent().is_some(),
                    !future.is_empty() || !n.children().is_empty(),
                )
            }
        };
        let mut number_map = BTreeMap::new();
        let mut last = None;
        if let Model::Record { record, node, .. } = &self.model {
            let mut count = 0;
            for id in record.tree().path(*node).map_err(failure)? {
                match record.tree().node(id).map_err(failure)?.action() {
                    Some(RecordAction::Move(m)) => {
                        count += 1;
                        number_map.insert(m.at, count);
                        last = Some(m.at);
                    }
                    Some(RecordAction::Setup(s)) => {
                        for c in s.black.iter().chain(&s.white).chain(&s.clear) {
                            number_map.remove(c);
                        }
                        last = None;
                    }
                    Some(RecordAction::Pass(_)) => last = None,
                    _ => (),
                }
            }
        } else {
            for (i, m) in history.iter().enumerate() {
                number_map.insert(m.at, i + 1);
                last = Some(m.at);
            }
        }
        let mut overlays: BoardAnnotations = annotations
            .extensions
            .get("sdkBoard")
            .map(|v| serde_json::from_value(v.clone()))
            .transpose()
            .map_err(failure)?
            .unwrap_or_default();
        for (kind, values) in &annotations.sgf {
            if !["LB", "AR", "SQ", "CR", "TR", "MA"].contains(&kind.as_str()) {
                continue;
            }
            for value in values {
                let parsed: Result<(), String> = (|| {
                    if kind == "AR" {
                        let (a, b) = value.split_once(':').ok_or("invalid AR")?;
                        overlays.arrows.push(Arrow {
                            from: decode_sgf_point(a).map_err(failure)?,
                            to: decode_sgf_point(b).map_err(failure)?,
                            color: None,
                        });
                    } else if kind == "LB" {
                        let (p, text) = value.split_once(':').ok_or("invalid LB")?;
                        overlays.markers.push(Marker {
                            at: decode_sgf_point(p).map_err(failure)?,
                            text: text.into(),
                            color: None,
                        });
                    } else {
                        let text = match kind.as_str() {
                            "SQ" => "□",
                            "CR" => "○",
                            "TR" => "△",
                            _ => "×",
                        };
                        overlays.markers.push(Marker {
                            at: decode_sgf_point(value).map_err(failure)?,
                            text: text.into(),
                            color: None,
                        });
                    }
                    Ok(())
                })();
                if let Err(e) = parsed {
                    diagnostics.push(Diagnostic {
                        node: node_id.clone().unwrap_or_else(|| "0".into()),
                        message: format!("SGF overlay {kind}: {e}; raw value retained"),
                    });
                }
            }
        }
        let mut snapshot = Snapshot {
            revision: self.revision.to_string(),
            mode: mode.into(),
            cells: p.board().cells().to_vec(),
            side: p.side_to_move(),
            last_move: last,
            move_numbers: number_map
                .into_iter()
                .map(|(at, number)| MoveNumber { at, number })
                .collect(),
            forbidden: p
                .forbidden_points()
                .into_iter()
                .map(|(at, k)| ForbiddenPoint {
                    at,
                    reason: k.as_str().into(),
                })
                .collect(),
            candidates: annotations.candidates.clone(),
            markers: overlays.markers,
            arrows: overlays.arrows,
            annotations,
            record_id,
            node_id,
            status,
            capabilities: Capabilities {
                play: status == Some(MoveEffect::Continue) || status.is_none(),
                setup: mode == "record",
                undo,
                redo,
                record: mode == "record",
            },
            diagnostics,
            position: p,
        };
        if let Some(package) = self.imported_package() {
            snapshot.move_numbers = package
                .move_numbers
                .into_iter()
                .map(|n| MoveNumber {
                    at: n.at,
                    number: n.number,
                })
                .collect();
            snapshot.last_move = package.last_move;
        }
        Ok(snapshot)
    }
}
/// Render lookup tables are produced by the core, never reimplemented in TypeScript.
pub fn geometry() -> Value {
    json!({"forward":Symmetry::ALL.map(|s|(0..225).map(|i|s.apply(Coord::from_index(i).unwrap()).index()).collect::<Vec<_>>()),"inverse":Symmetry::ALL.map(|s|(0..225).map(|i|s.inverse().apply(Coord::from_index(i).unwrap()).index()).collect::<Vec<_>>()),"compose":Symmetry::ALL.map(|s|Symmetry::ALL.map(|t|s.then(t)as usize))})
}
