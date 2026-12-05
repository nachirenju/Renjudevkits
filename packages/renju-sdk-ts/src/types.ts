/** Wire contract for renju-session. Rust contract/parity tests guard this small hand-written facade. */
export type Point = readonly [number, number];
export type Color = "Black" | "White";
export type Rules = "Renju" | "Freestyle" | "ExactFive";
export type Cell = 0 | 1 | 2;
export type NodeId = string;
export interface Position {
  board: Cell[];
  side: Color;
  rules: Rules;
  context: "FreePlay";
}
export interface SourceRef {
  recordId: string;
  nodeId: NodeId;
  [key: string]: unknown;
}
export interface PositionPackage {
  format: "renju-position";
  schemaVersion: 1;
  position: Position;
  orientation: number;
  source: SourceRef | null;
  annotations: Annotations;
  moveNumbers: { at: Point; number: number }[];
  lastMove: Point | null;
  [key: string]: unknown;
}
export type PuzzleGoal =
  | { kind: "firstMove" }
  | { kind: "sequence" }
  | { kind: "reachPosition"; target: Position; symmetric: boolean }
  | { kind: "vcf"; attacker: Color };
export interface Puzzle {
  format: "renju-puzzle";
  schemaVersion: 1;
  id: string;
  initial: PositionPackage;
  solver: Color;
  goal: PuzzleGoal;
  solutions: RecordDto;
  acceptedNodes: NodeId[];
  answersComplete: boolean;
  evidence: {
    author: string | null;
    method: "authored" | "vcf" | "vcfVariations";
    status: "authored" | "found" | "partial";
    maxDepth: number | null;
    timeLimitMs: number | null;
    [key: string]: unknown;
  };
  [key: string]: unknown;
}
export interface AnswerReport {
  basis: "registeredLine" | "targetPosition";
  status: "accepted" | "prefix" | "mismatch" | "unknown";
  matchedNodes: NodeId[];
  exhaustive: boolean;
}
export interface PositionMatch {
  source: SourceRef;
  position: Position;
  annotations: Annotations;
  toQuery: number;
}
export interface WorkspaceStorage {
  read(key: string, previous?: boolean): Promise<string | null>;
  write(key: string, text: string): Promise<void>;
  remove(key: string): Promise<void>;
}
export interface Move {
  at: Point;
  stone: Color;
}
export interface Evaluation {
  engine: string;
  perspective: Color | null;
  unit: string;
  value: unknown;
  raw: string | null;
  depth: number | null;
  nodes: number | null;
  time_ms: number | null;
  pv: Move[];
  [key: string]: unknown;
}
export interface Candidate {
  at: Point;
  label: string | null;
  evaluations: Evaluation[];
  [key: string]: unknown;
}
export interface Annotations {
  comment: string;
  candidates: Candidate[];
  evaluations: Evaluation[];
  tags: string[];
  sgf: Record<string, string[]>;
  [key: string]: unknown;
}
export interface Marker {
  at: Point;
  text: string;
  color: string | null;
}
export interface Arrow {
  from: Point;
  to: Point;
  color: string | null;
}
export interface BoardAnnotations {
  markers: Marker[];
  arrows: Arrow[];
}
export type PatternKind =
  | "five"
  | "straightFour"
  | "four"
  | "openThree"
  | "two";
export interface PatternLine {
  kind: PatternKind;
  stone: Color;
  stones: Point[];
  extensions: Point[];
}
export interface PatternReport {
  revision: string;
  patterns: PatternLine[];
}
export interface AnnotationPatch {
  comment?: string;
  candidates?: Candidate[];
  evaluations?: Evaluation[];
  tags?: string[];
  sgf?: Record<string, string[]>;
  extensions?: Record<string, unknown>;
}
export type Status =
  | "Continue"
  | "DrawFullBoard"
  | { Win: { winner: Color } }
  | null;
export interface Snapshot {
  revision: string;
  mode: "game" | "record";
  position: Position;
  cells: Cell[];
  side: Color;
  last_move: Point | null;
  move_numbers: { at: Point; number: number }[];
  forbidden: { at: Point; reason: string }[];
  candidates: Candidate[];
  markers: Marker[];
  arrows: Arrow[];
  annotations: Annotations;
  record_id: string | null;
  node_id: NodeId | null;
  status: Status;
  capabilities: {
    play: boolean;
    setup: boolean;
    undo: boolean;
    redo: boolean;
    record: boolean;
  };
  diagnostics: { node: NodeId; message: string }[];
}
export interface Geometry {
  forward: number[][];
  inverse: number[][];
  compose: number[][];
}
export type Action =
  | { kind: "Move"; value: Move }
  | {
      kind: "Setup";
      value: {
        black: Point[];
        white: Point[];
        clear: Point[];
        next: Color | null;
      };
    }
  | { kind: "Pass"; value: Color };
export interface RecordNode {
  id: NodeId;
  parent: NodeId | null;
  children: NodeId[];
  action: Action | null;
  annotations: Annotations;
  [key: string]: unknown;
}
export interface RecordTree {
  root: NodeId;
  next: NodeId;
  nodes: Record<NodeId, RecordNode>;
  [key: string]: unknown;
}
export interface RecordDto {
  id: string;
  initial: Position;
  metadata: Record<string, unknown>;
  tree: RecordTree;
  [key: string]: unknown;
}
export interface ExportResult {
  text: string;
  losses: { node: NodeId | null; field: string; reason: string }[];
}
export interface Inspection {
  legal: boolean;
  reason?: string;
  effect?: Status;
}
export type AnalysisKind = "vcf" | "threats" | "vcfVariations";
export type AnalysisStatus =
  | "found"
  | "notFound"
  | "incomplete"
  | "timeout"
  | "cancelled"
  | "complete"
  | "partial";
export interface SearchOptions {
  attacker?: Color | null;
  maxDepth?: number;
  timeLimitMs?: number;
  mode?: "fast" | "shortest";
  maxVariations?: number;
}
export interface AnalysisReport {
  revision: string;
  kind: AnalysisKind;
  attacker: Color;
  status: AnalysisStatus;
  pv: Move[];
  threats: Point[];
  variations: Move[][];
}
export interface AnalysisResponse {
  ok: boolean;
  report: AnalysisReport | null;
  error: string | null;
}
export type Operation =
  | { command: "exportPosition"; orientation: number }
  | { command: "importPosition"; text: string; recordId: string }
  | { command: "validatePuzzle"; text: string }
  | {
      command: "checkPuzzleAnswer";
      text: string;
      moves: Move[];
      orientation: number;
    }
  | { command: "searchRecords"; records: RecordDto[]; symmetric: boolean }
  | { command: "captureDocument" }
  | { command: "restoreDocument"; text: string }
  | { command: "markSaved"; savedRevision: string }
  | { command: "getEditingState" }
  | { command: "editUndo" }
  | { command: "editRedo" }
  | { command: "createGame"; initial: Position | null }
  | { command: "createRecord"; initial: Position | null; recordId: string }
  | { command: "convertToRecord"; recordId: string }
  | { command: "loadJson"; text: string }
  | { command: "loadNotation"; text: string }
  | {
      command: "loadSgf";
      text: string;
      legacy: boolean;
      index: number;
      mainlineEnd?: boolean;
    }
  | { command: "exportJson" }
  | { command: "exportSgf"; standard: boolean }
  | { command: "play"; at: Point }
  | { command: "undo" }
  | { command: "redo" }
  | { command: "setSetupStone"; at: Point; cell: Cell; next: Color | null }
  | { command: "inspectMove"; at: Point }
  | { command: "getForbiddenPoints" }
  | { command: "getPatterns" }
  | { command: "getSnapshot" }
  | { command: "selectNode"; node: NodeId; strict: boolean }
  | { command: "appendVariation"; parent: NodeId; action: Action | null }
  | { command: "removeVariation"; node: NodeId }
  | { command: "promoteMainline"; node: NodeId }
  | { command: "updateAnnotation"; node: NodeId; patch: AnnotationPatch }
  | { command: "getRecordTree" }
  | { command: "getGeometry" };
export interface WireResponse {
  ok: boolean;
  snapshot: Snapshot | null;
  data: unknown;
  error: string | null;
}

export interface VctOptions {
  timeLimitMs?: number;
}

export interface VctReport {
  revision: string;
  status: "Proven" | "Likely" | "NotFound" | "Timeout" | "Cancelled" | "VerifyFailed";
  statusJa: string;
  attacker: Color;
  mainLine: { at: Point; stone: Color; label: string; kind: string | null }[];
  stats: {
    elapsedMs: number;
    verifyMs: number;
    nodes: number;
    expansions: number;
    vcfCalls: number;
    proofSize: number;
  };
  verifyError: string | null;
  strategy: string;
}
