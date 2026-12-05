# 共通データ構造・主要API案

これは設計用のシグネチャです。以下の型・関数はまだ実装されていません。初回にすべて公開せず、段階ごとに必要なAPIだけを確定します。

## 1. コア型と不変条件

```rust
// private fields。new / TryFrom / デシリアライズ境界で0..15を検証。
pub struct Coord { x: u8, y: u8 }
pub enum Stone { Black, White }
pub enum Cell { Empty, Black, White }
pub struct Board { cells: [Cell; 225] }

pub enum LineRules { Renju, Freestyle, ExactFive }
pub struct RuleSpec { line_rules: LineRules, semantics_version: u16 }
pub enum PlayContext { FreePlay } // 初期対応のみ。未知文脈はUnsupportedContext。

pub struct Position {
    board: Board,
    side_to_move: Stone,
    rules: RuleSpec,
    context: PlayContext,
}
pub struct Move { pub at: Coord, pub stone: Stone }
pub enum ForbiddenKind { Overline, DoubleFour, DoubleThree }
pub enum MoveEffect { Continue, Win { winner: Stone }, DrawFullBoard }
pub struct MoveInspection { pub effect: MoveEffect }

pub enum MoveError {
    Occupied(Coord), WrongTurn, GameOver,
    Forbidden(ForbiddenKind), UnsupportedContext,
}
pub enum InputError { OutOfBounds, InvalidCellValue, InvalidEncoding, InvalidShape }
```

内部の `Board` は石配置だけ。石数の偶奇を手番として公開しない。自由配置から通常着手へ進むときは手番・ルールを明示する。Coordを不正に構築できるpublic fieldや、serde deriveだけで範囲検査を迂回する経路を作らない。

終局済みかどうかは `Game` が管理する。研究の初期局面に既存五連等がある場合は構築時に診断し、strict対局を開始できるかと、表示・保存できるかを別にする。最後の着手を知らない任意盤面から、唯一の勝者を推測しない。

### 最小API

```rust
impl Coord {
    pub fn new(x: u8, y: u8) -> Result<Self, InputError>;
    pub fn from_index(index: usize) -> Result<Self, InputError>;
    pub fn x(self) -> u8;
    pub fn y(self) -> u8;
    pub fn index(self) -> usize;                 // y*15+x
    pub fn parse_label(text: &str) -> Result<Self, InputError>; // A15=(0,0)
    pub fn label(self) -> String;               // A–O / 15–1
}
impl Board {
    pub fn empty() -> Self;
    pub fn get(&self, at: Coord) -> Cell;
    pub fn try_from_cells(cells: &[u8]) -> Result<Self, InputError>;
    pub fn cells(&self) -> &[Cell; 225];
}
impl Position {
    pub fn new(board: Board, side: Stone, rules: RuleSpec,
               context: PlayContext) -> Result<Self, PositionError>;
    pub fn inspect(&self, at: Coord) -> Result<MoveInspection, MoveError>;
    pub fn forbidden(&self, at: Coord) -> Result<Option<ForbiddenKind>, MoveError>;
    pub fn forbidden_points(&self) -> Vec<(Coord, ForbiddenKind)>;
}
```

`forbidden` は黒を当該空点に置いた場合の幾何学的判定。手番が白でも研究用に呼べる。`inspect` は実手番を含む通常着手を検査する。占有点は `Err(Occupied)` であり、`Ok(None)` という合法点とは区別する。五目並べ規則に対するforbiddenは空集合。

`MoveInspection` は黒の五連と禁手が同時にできる場合をWinとして返す。候補点とは関係ない既存五連によって今回の禁手を免除しない。

## 2. Game・直線履歴・自由配置

```rust
pub struct Game { /* Position、終局状態、履歴、Redo */ }
impl Game {
    pub fn from_position(initial: Position) -> Result<Self, PositionError>;
    pub fn position(&self) -> &Position;
    pub fn play(&mut self, at: Coord) -> Result<MoveEffect, MoveError>;
    pub fn undo(&mut self) -> Option<Move>;
    pub fn redo(&mut self) -> Option<Move>;
    pub fn moves(&self) -> &[Move];
}

pub struct BoardEditor { /* Board */ }
impl BoardEditor {
    pub fn from_board(board: Board) -> Self;
    pub fn set(&mut self, at: Coord, cell: Cell);
    pub fn remove(&mut self, at: Coord);
    pub fn snapshot(&self) -> Board;
    pub fn into_position(self, side: Stone, rules: RuleSpec,
                         context: PlayContext) -> Result<Position, PositionError>;
}
```

`set` は同色なら消すtoggleではなく明示的な配置。viewerのtoggle操作はアプリ側の入力操作としてset/removeを呼ぶ。GameのUndoはsetup石を取り去らず、勝敗・手番も元に戻す。編集自体のUndoが必要なら編集transactionを履歴にするが、通常対局の着手数には数えない。

想定利用例（未実装）:

```rust
let start = Position::new(Board::empty(), Stone::Black,
                         RuleSpec::renju_v1(), PlayContext::FreePlay)?;
let mut game = Game::from_position(start)?;
game.play(Coord::parse_label("H8")?)?;
let snapshot = game.position(); // UI・保存・indexへの共通入力
```

## 3. 対称とキー

```rust
pub enum Symmetry { T0, T1, T2, T3, T4, T5, T6, T7 }
impl Symmetry {
    pub const ALL: [Self; 8];
    pub fn apply(self, at: Coord) -> Coord;
    pub fn inverse(self) -> Self;
    pub fn then(self, next: Self) -> Self; // next(self(p))
}
pub struct LegacyViewerHash(u64);
pub struct PositionKey { /* versionと完全配置・手番・rule/context */ }
pub struct CanonicalPosition {
    pub position: Position,
    pub key: PositionKey,
    pub legacy_hash: LegacyViewerHash,
    pub to_canonical: Symmetry,
}
pub fn canonicalize(position: &Position) -> CanonicalPosition;
pub fn exact_key(position: &Position) -> PositionKey;
pub fn same_position(a: &Position, b: &Position, symmetry: bool) -> bool;
```

旧viewer同様のtuple `(hash, packed_board, transform_number)` で正規化の向きを選ぶ案。`exact_key` では変換しない。metadata・ノードコメント・着手順は局面等値性には含めない。合法性に影響する新しい開局文脈等を導入したらkey schemaも更新する。

外部テキストkeyの提案形:

```text
rjpos1:viewer-lcg1:15:renju-rules1:free:b:<canonical-board-57bytes-hex>
```

上記は記法案で、既存キーを置換済みではない。225交点をrow-majorで、各交点2bit、同一byte内で交点順に下位bitから格納。最後のbyteの未使用bitは0。hashを含める場合もfull boardと文脈を捨てない。完全一致と対称一致のindexを別字段にし、key文字列だけで保存ノードを特定しない。

## 4. 棋譜・変化ツリー

```rust
pub struct RecordId(/* stable string */);
pub struct NodeId(/* stable integer internally; string over JSON */);
pub struct GameRecord {
    pub id: RecordId,
    pub metadata: Metadata,
    pub initial: Position,
    pub tree: MoveTree,
    pub extensions: Extensions,
}
pub struct Metadata {
    pub black: Option<String>, pub white: Option<String>,
    pub event: Option<String>, pub date: Option<String>,
    pub result: RecordedResult,
    // 元形式の日付文字列等を別途保持。日時を推測しない。
}
pub enum RecordAction {
    Move(Move),
    Setup(SetupDelta),        // 黒/白/削除と必要なら次手番
}
pub struct RecordNode {
    pub id: NodeId,
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>, // 先頭が主変化。外部から直接変更しないAPI
    pub action: Option<RecordAction>,
    pub annotations: NodeAnnotations,
}
pub struct NodeAnnotations {
    pub comment: String, pub tags: Vec<String>,
    pub marks: Vec<BoardMark>, pub arrows: Vec<BoardArrow>,
    pub candidates: Vec<CandidateAnnotation>,
    pub evaluations: Vec<Evaluation>,
    pub extensions: Extensions,
}
```

rootは通常actionなし。着手なしの注釈ノードも表現する。Moveには明示色を記録し、棋譜読込で色を偶奇に書き換えない。setupはmove countを増やさない。パス等の非対応actionは、初期readerが黙って削除しないようエラーまたはraw拡張として保持する。

```rust
impl MoveTree {
    pub fn append(&mut self, parent: NodeId, action: RecordAction)
        -> Result<NodeId, TreeError>;
    pub fn remove_subtree(&mut self, node: NodeId) -> Result<(), TreeError>;
    pub fn promote_mainline(&mut self, node: NodeId) -> Result<(), TreeError>;
    pub fn annotate(&mut self, node: NodeId, value: NodeAnnotations)
        -> Result<(), TreeError>;
}
pub enum ReplayPolicy { Structural, StrictGame }
pub struct ReplayReport { pub position: Position, pub issues: Vec<RecordIssue> }
pub fn replay(record: &GameRecord, node: NodeId, policy: ReplayPolicy)
    -> Result<ReplayReport, RecordError>;
```

Structuralは座標・木の整合を検証し、棋譜の禁手や終局後手順等を診断できる。StrictGameは対象ルールで合法な手順のみを許す。構文的に保存できても盤面へ一意に適用できない不正データは問題位置を返す。

JSONの最小保存例（提案。未知schemaの自動変換は行わない）:

```json
{
  "schemaVersion": 1,
  "coordinateSystem": "xy-top-left-0-14",
  "id": "record-1",
  "rules": {"lineRules": "renju", "semanticsVersion": 1},
  "metadata": {"black": "黒番", "white": "白番", "result": "unknown"},
  "initial": {"black": [], "white": [], "sideToMove": "black", "context": "freePlay"},
  "root": "0",
  "nodes": [
    {"id": "0", "parent": null, "children": ["1"], "action": null, "annotations": {}},
    {"id": "1", "parent": "0", "children": [], "action": {"kind": "move", "stone": "black", "at": {"x": 7, "y": 7}}, "annotations": {"comment": "初手"}}
  ],
  "extensions": {}
}
```

候補・評価は採点単位・視点を保持する。`Evaluation {engine_identity, root_key, perspective, score_kind, raw, depth, nodes, time, pv}` を基本に、mate/probability/WDL/engine scoreを区別する。丸められた表示文字列を正本にしない。外部ファイルで表せない評価字段はexport lossとして扱う。

## 5. Formats API

```rust
pub enum RecordFormat { RenLib, YixinDb, Sgf, SdkJson /* 後続: XML/RIF等 */ }
pub struct ImportOptions { /* format、legacy profile、encoding、limits */ }
pub struct ImportReport {
    pub records: Vec<GameRecord>,
    pub position_book: Option<PositionBook>, // DBが本来保持する局面集合
    pub issues: Vec<ImportIssue>,
    pub complete: bool,
}
pub fn read(bytes: &[u8], options: &ImportOptions)
    -> Result<ImportReport, FormatError>;
pub struct ExportReport { pub bytes: Vec<u8>, pub losses: Vec<ExportLoss> }
pub fn write(record: &GameRecord, format: RecordFormat, options: &ExportOptions)
    -> Result<ExportReport, FormatError>;
```

DBを読み込んだだけでは原本にない着手履歴をGameRecordに偽造しない。viewer互換の再構成treeは生成物として区別する。`PositionBook` は局面とコメント・候補等の集合を表すformats内部型から開始し、汎用graph frameworkにはしない。

新しいAPIは `std::fs::read` やfile pickerを必須にせずbyte slice/readerへ分離する。読込途中打切り、文字化け、未知字段、DBでの履歴喪失をissue/lossで明示する。既定のexportは必要情報の欠落をエラーにし、呼出側が指定した損失のみ許容する。

## 6. 検索API

```rust
pub enum MatchMode { Exact, EightSymmetries }
pub struct PositionOccurrence {
    pub record_id: RecordId, pub node_id: NodeId,
    pub ply: u16, pub to_canonical: Symmetry,
}
pub struct PositionQuery { pub position: Position, pub mode: MatchMode }
pub struct PositionIndex { /* full-key -> all occurrences */ }
impl PositionIndex {
    pub fn add_record(&mut self, record: &GameRecord) -> Result<(), IndexError>;
    pub fn remove_record(&mut self, id: &RecordId);
    pub fn find(&self, query: &PositionQuery) -> Vec<PositionOccurrence>;
    pub fn candidates(&self, query: &PositionQuery) -> Vec<CandidateSummary>;
}
```

同一Game内の複数到達・別の枝・別の手順を返す。`CandidateSummary` ではoccurrence_countとdistinct_game_countを分ける。現在の棋譜内だけを探す場合はrecord_idでfilter。SQLiteも同じquery/result DTOを使い、インデックス実体をtreeから分離する。

## 7. エンジンAPI

```rust
pub struct EngineLaunch {
    pub executable: PathBuf, pub args: Vec<OsString>,
    pub working_directory: PathBuf, pub adapter: AdapterKind,
}
pub struct SearchRequest {
    pub position: Position,
    pub chronological_history: Option<Vec<Move>>,
    pub limits: SearchLimits, pub multipv: u16,
}
pub enum EngineEvent {
    Ready(EngineIdentity), Info(SearchInfo), BestMove(Coord),
    Cancelled, Failed(EngineError), Exited(ExitInfo), Log(RawLine),
}
pub struct EventEnvelope {
    pub engine_id: EngineId, pub generation: u64,
    pub request_id: Option<RequestId>, pub root_key: Option<PositionKey>,
    pub event: EngineEvent,
}
impl EngineSession {
    pub fn start(spec: EngineLaunch) -> Result<Self, EngineError>;
    pub fn initialize(&mut self, rules: RuleSpec, deadline: Duration)
        -> Result<(), EngineError>;
    pub fn search(&mut self, request: SearchRequest) -> Result<RequestId, EngineError>;
    pub fn try_event(&mut self) -> Option<EventEnvelope>;
    pub fn cancel(&mut self, request: RequestId) -> Result<(), EngineError>;
    pub fn shutdown(&mut self) -> Result<(), EngineError>;
}
```

start/initializeの待機はnative workerで実行しUI threadを止めない。`cancel` の結果は停止要求を送ったことだけでなく、Sessionの状態・後続Cancelled/Exitedで確認する。OS transportはバイト送受信・exitだけの内部interface。プロセス管理機能をcoreのGameへ入れない。

`EngineError` はSpawn、InitializationTimeout、SearchTimeout、Protocol、InvalidMove、HistoryRequired、UnsupportedCapability、UnsupportedPlatform、PipeClosed、Exited等。返された座標はcoreで検査してからGameに適用。MultiPV非対応時のbest一手とnative複数候補を区別する。

複数engineは `EngineManager {EngineId -> EngineSession}` から始め、同時数・メモリ・CPU上限を呼出側が設定する。大会・配信・対戦組合せはSDKの機能にしない。

## 8. React / TypeScript境界

```ts
type Coord = Readonly<{x: number; y: number}>;
type Cell = 0 | 1 | 2;
interface BoardView {
  readonly cells: readonly Cell[]; // 225、row-major、境界で検証
  readonly moveNumbers?: readonly {at: Coord; number: number}[];
  readonly lastMove?: Coord;
}
interface RenjuBoardProps {
  view: BoardView;
  interaction: 'readonly' | 'play' | 'setup' | 'annotate';
  orientation?: number; // viewer T0..T7、境界で検証
  showCoordinates?: boolean;
  theme?: BoardTheme;
  overlays?: readonly BoardOverlay[];
  onPointIntent?: (at: Coord) => void;
  onBackIntent?: () => void;
  onAnnotationIntent?: (edit: AnnotationIntent) => void;
}
```

BoardOverlayはcandidate/forbidden/marker/label/arrowのunion。矢印の始終点、文字色、半径等を明示。coreから得た候補・禁手をpropsとして渡す。NumberやCoordのTypeScript型だけを信頼せず、WASM/Tauri境界で範囲を検査する。

UIの入力は常に元盤面座標で返す。表示の回転後のpixel座標を直接Gameへ渡さない。readonlyでは候補選択・右クリック・タッチ・キーボードを含めて盤面編集intentを出さない。

サンプルの想定接続（未実装）:

```tsx
<RenjuBoard view={snapshot.view} interaction="play"
  overlays={snapshot.forbiddenMarks}
  onPointIntent={async at => setSnapshot(await sdk.play(at))}/>
```

TS facadeは `createWasmSdk` と `createTauriSdk` の同じcommand/result型を提供する。schemaとDTOをRust側の定義から生成する方式を優先し、ルールのTS再実装を置かない。backend切替はアプリが行い、UIからTauriをimportしない。
