export * from "./types";
export * from "./storage";
import type {
  Point,
  Cell,
  Color,
  Position,
  NodeId,
  Snapshot,
  Geometry,
  WireResponse,
  Operation,
  Action,
  AnnotationPatch,
  RecordDto,
  ExportResult,
  Inspection,
  PatternReport,
  AnalysisKind,
  AnalysisReport,
  AnalysisResponse,
  SearchOptions,
  VctOptions,
  VctReport,
  Move,
  Puzzle,
  AnswerReport,
  PositionMatch,
  WorkspaceStorage,
} from "./types";
export function validateAnalysisReport(value: unknown): AnalysisReport {
  const r = value as AnalysisReport;
  decimal(r?.revision);
  if (
    !["vcf", "threats", "vcfVariations"].includes(r.kind) ||
    !["Black", "White"].includes(r.attacker) ||
    ![
      "found",
      "notFound",
      "incomplete",
      "timeout",
      "cancelled",
      "complete",
      "partial",
    ].includes(r.status) ||
    !Array.isArray(r.pv) ||
    !Array.isArray(r.threats) ||
    !Array.isArray(r.variations) ||
    r.variations.length > 512
  )
    throw new Error("invalid analysis report");
  if (r.pv.length > 225 || r.threats.length > 225)
    throw new Error("analysis result too large");
  const used = new Set<string>();
  let next = r.attacker;
  for (const move of r.pv) {
    checkPoint(move.at);
    if (move.stone !== next || used.has(move.at.join(",")))
      throw new Error("invalid analysis PV");
    used.add(move.at.join(","));
    next = next === "Black" ? "White" : "Black";
  }
  for (const path of r.variations) {
    if (!Array.isArray(path) || !path.length || path.length > 225)
      throw new Error("invalid variation");
    const seen = new Set<string>();
    let color = r.attacker;
    for (const m of path) {
      checkPoint(m.at);
      if (m.stone !== color || seen.has(m.at.join(",")))
        throw new Error("invalid variation move");
      seen.add(m.at.join(","));
      color = color === "Black" ? "White" : "Black";
    }
  }
  const points = new Set<string>();
  for (const p of r.threats) {
    checkPoint(p);
    if (points.has(p.join(","))) throw new Error("duplicate threat");
    points.add(p.join(","));
  }
  if (
    r.kind === "vcf"
      ? r.threats.length !== 0 ||
        r.variations.length !== 0 ||
        !["found", "notFound", "incomplete", "timeout", "cancelled"].includes(
          r.status,
        ) ||
        (r.status === "found" ? !r.pv.length : r.pv.length !== 0)
      : r.kind === "threats"
        ? r.pv.length !== 0 ||
          r.variations.length !== 0 ||
          !["complete", "partial", "cancelled"].includes(r.status)
        : r.pv.length !== 0 ||
          r.threats.length !== 0 ||
          !["found", "notFound", "partial", "cancelled"].includes(r.status) ||
          (r.status === "found"
            ? !r.variations.length
            : r.status !== "partial" && r.variations.length !== 0)
  )
    throw new Error("inconsistent analysis result");
  return r;
}
type AnalysisTransport = (
  request: string,
  signal: AbortSignal,
) => Promise<string>;
function aborted() {
  return new DOMException("Analysis cancelled", "AbortError");
}
function workerAnalysis(
  workerUrl: string,
  moduleUrl: string,
): AnalysisTransport {
  return (request, signal) =>
    new Promise((resolve, reject) => {
      if (signal.aborted) {
        reject(aborted());
        return;
      }
      const worker = new Worker(workerUrl, { type: "module" });
      const finish = (error?: unknown, result?: string) => {
        signal.removeEventListener("abort", cancel);
        worker.terminate();
        error ? reject(error) : resolve(result!);
      };
      const cancel = () => finish(aborted());
      signal.addEventListener("abort", cancel, { once: true });
      worker.onmessage = ({ data }) =>
        data.error
          ? finish(new Error(data.error))
          : typeof data.result === "string"
            ? finish(undefined, data.result)
            : finish(new Error("invalid worker result"));
      worker.onerror = (e) =>
        finish(new Error(`Analysis worker failed: ${e.message}`));
      worker.postMessage({ moduleUrl, request });
    });
}
export const PATTERN_KINDS = [
  "five",
  "straightFour",
  "four",
  "openThree",
  "two",
] as const;
export function validatePatternReport(v: unknown): PatternReport {
  const report = v as PatternReport;
  decimal(report?.revision);
  if (!Array.isArray(report.patterns)) throw new Error("invalid patterns");
  for (const line of report.patterns) {
    if (
      !PATTERN_KINDS.includes(line.kind) ||
      !["Black", "White"].includes(line.stone) ||
      !Array.isArray(line.stones) ||
      !Array.isArray(line.extensions)
    )
      throw new Error("invalid pattern line");
    const count = { five: 5, straightFour: 4, four: 4, openThree: 3, two: 2 }[
      line.kind
    ];
    if (
      line.kind === "five"
        ? line.stones.length < 5
        : line.stones.length !== count
    )
      throw new Error("invalid pattern size");
    for (const p of [...line.stones, ...line.extensions]) checkPoint(p);
    const occupied = new Set(line.stones.map((p) => p.join(",")));
    if (
      occupied.size !== line.stones.length ||
      new Set(line.extensions.map((p) => p.join(","))).size !==
        line.extensions.length ||
      line.extensions.some((p) => occupied.has(p.join(",")))
    )
      throw new Error("invalid pattern points");
    const [first, last] = [line.stones[0], line.stones[line.stones.length - 1]];
    const dx = Math.sign(last[0] - first[0]),
      dy = Math.sign(last[1] - first[1]);
    if (
      (dx === 0 && dy === 0) ||
      [...line.stones, ...line.extensions].some(
        (p) => (p[0] - first[0]) * dy !== (p[1] - first[1]) * dx,
      ) ||
      line.stones.some(
        (p, i) =>
          i > 0 &&
          (p[0] - line.stones[i - 1][0]) * dx +
            (p[1] - line.stones[i - 1][1]) * dy <=
            0,
      )
    )
      throw new Error("non-collinear pattern");
    const extensions = line.extensions.length;
    if (
      line.kind === "five"
        ? extensions !== 0
        : line.kind === "straightFour"
          ? extensions !== 2
          : line.kind === "four"
            ? extensions !== 1
            : extensions < 1
    )
      throw new Error("invalid pattern extensions");
  }
  return report;
}
export function checkPoint(p: unknown): asserts p is Point {
  if (
    !Array.isArray(p) ||
    p.length !== 2 ||
    !p.every((n) => Number.isInteger(n) && n >= 0 && n < 15)
  )
    throw new Error("invalid coordinate");
}
function decimal(v: unknown): asserts v is string {
  if (
    typeof v !== "string" ||
    !/^\d+$/.test(v) ||
    BigInt(v) > 18446744073709551615n
  )
    throw new Error("invalid ID/revision");
}
export function validateGeometry(v: unknown): Geometry {
  const g = v as Geometry;
  for (const map of [g?.forward, g?.inverse]) {
    if (!Array.isArray(map) || map.length !== 8)
      throw new Error("invalid symmetry table");
    for (const row of map)
      if (
        !Array.isArray(row) ||
        row.length !== 225 ||
        new Set(row).size !== 225 ||
        !row.every((n) => Number.isInteger(n) && n >= 0 && n < 225)
      )
        throw new Error("invalid coordinate table");
  }
  if (
    g.compose?.length !== 8 ||
    g.compose.some(
      (r) =>
        r.length !== 8 || r.some((n) => !Number.isInteger(n) || n < 0 || n > 7),
    )
  )
    throw new Error("invalid composition table");
  for (let s = 0; s < 8; s++) {
    for (let i = 0; i < 225; i++) {
      if (g.inverse[s][g.forward[s][i]] !== i)
        throw new Error("inconsistent inverse table");
      for (let t = 0; t < 8; t++)
        if (g.forward[g.compose[s][t]][i] !== g.forward[t][g.forward[s][i]])
          throw new Error("inconsistent composition table");
    }
  }
  return g;
}
export function validateSnapshot(v: unknown): Snapshot {
  const s = v as Snapshot;
  decimal(s?.revision);
  if (
    !["game", "record"].includes(s.mode) ||
    !Array.isArray(s.cells) ||
    s.cells.length !== 225 ||
    !s.cells.every((v) => [0, 1, 2].includes(v)) ||
    !["Black", "White"].includes(s.side)
  )
    throw new Error("invalid board DTO");
  if (
    !s.position ||
    s.position.board?.length !== 225 ||
    s.position.board.some((v, i) => v !== s.cells[i]) ||
    s.position.side !== s.side ||
    !["Renju", "Freestyle", "ExactFive"].includes(s.position.rules) ||
    s.position.context !== "FreePlay"
  )
    throw new Error("inconsistent position");
  if (s.node_id !== null) decimal(s.node_id);
  if (s.record_id !== null && typeof s.record_id !== "string")
    throw new Error("invalid record id");
  if (s.last_move !== null) checkPoint(s.last_move);
  for (const group of [s.move_numbers, s.forbidden, s.candidates, s.markers]) {
    if (!Array.isArray(group)) throw new Error("invalid overlay");
    for (const item of group) checkPoint(item.at);
  }
  for (const a of s.arrows) {
    checkPoint(a.from);
    checkPoint(a.to);
  }
  if (s.move_numbers.some((n) => !Number.isInteger(n.number) || n.number < 1))
    throw new Error("invalid move number");
  if (
    !s.annotations ||
    typeof s.annotations.comment !== "string" ||
    !Array.isArray(s.annotations.candidates) ||
    !Array.isArray(s.annotations.evaluations) ||
    !Array.isArray(s.annotations.tags) ||
    !s.annotations.sgf
  )
    throw new Error("invalid annotations");
  if (
    s.status !== null &&
    s.status !== "Continue" &&
    s.status !== "DrawFullBoard" &&
    !(
      typeof s.status === "object" &&
      ["Black", "White"].includes(s.status.Win?.winner)
    )
  )
    throw new Error("invalid terminal status");
  if (
    !s.capabilities ||
    !Object.values(s.capabilities).every((v) => typeof v === "boolean") ||
    !Array.isArray(s.diagnostics)
  )
    throw new Error("invalid state");
  for (const d of s.diagnostics) decimal(d.node);
  return s;
}
export class RenjuSdk {
  private queue: Promise<unknown> = Promise.resolve();
  private current: Snapshot | null = null;
  private listeners = new Set<(s: Snapshot) => void>();
  private closed = false;
  private disposal?: Promise<void>;
  private activeAnalysis?: AbortController;
  private saveQueue: Promise<unknown> = Promise.resolve();
  geometry!: Geometry;
  constructor(
    private send: (request: string) => Promise<string>,
    private close: () => void | Promise<void> = () => {},
    private analyzeTransport?: AnalysisTransport,
    private vctTransport?: {
      available: () => Promise<boolean>;
      solve: (snapshot: Snapshot, timeMs: number) => Promise<string>;
    },
  ) {}
  async initialize() {
    this.geometry = validateGeometry(
      (await this.request({ command: "getGeometry" })).data,
    );
    await this.getSnapshot();
    return this;
  }
  async exportPosition(orientation = 0) {
    return (await this.request({ command: "exportPosition", orientation }))
      .data as { text: string; exactKey: string; canonicalKey: string };
  }
  async importPosition(text: string, recordId = crypto.randomUUID()) {
    return (await this.request({ command: "importPosition", text, recordId }))
      .snapshot!;
  }
  async validatePuzzle(text: string) {
    return (await this.request({ command: "validatePuzzle", text }))
      .data as Puzzle;
  }
  async checkPuzzleAnswer(text: string, moves: Move[], orientation = 0) {
    return (
      await this.request({
        command: "checkPuzzleAnswer",
        text,
        moves,
        orientation,
      })
    ).data as AnswerReport;
  }
  async searchRecords(records: RecordDto[], symmetric = true) {
    return (
      await this.request({ command: "searchRecords", records, symmetric })
    ).data as PositionMatch[];
  }
  async editUndo() {
    return (await this.request({ command: "editUndo" })).snapshot!;
  }
  async editRedo() {
    return (await this.request({ command: "editRedo" })).snapshot!;
  }
  async getEditingState() {
    return (await this.request({ command: "getEditingState" })).data as {
      canUndo: boolean;
      canRedo: boolean;
      dirty: boolean;
    };
  }
  async captureDocument() {
    return (await this.request({ command: "captureDocument" })).data as {
      text: string;
      revision: string;
    };
  }
  async restoreDocument(text: string) {
    return (await this.request({ command: "restoreDocument", text })).snapshot!;
  }
  saveWorkspace(storage: WorkspaceStorage, key: string) {
    const save = this.saveQueue.then(async () => {
      const document = await this.captureDocument();
      await storage.write(key, document.text);
      try {
        await this.request({
          command: "markSaved",
          savedRevision: document.revision,
        });
        return { revision: document.revision, current: true };
      } catch (error) {
        if (String(error).includes("older revision"))
          return { revision: document.revision, current: false };
        throw error;
      }
    });
    this.saveQueue = save.catch(() => {});
    return save;
  }
  async loadWorkspace(
    storage: WorkspaceStorage,
    key: string,
    previous = false,
  ) {
    const text = await storage.read(key, previous);
    if (text === null) throw new Error("Workspace not found");
    return this.restoreDocument(text);
  }
  subscribe(listener: (s: Snapshot) => void) {
    this.listeners.add(listener);
    if (this.current) listener(this.current);
    return () => {
      this.listeners.delete(listener);
    };
  }
  private request(operation: Operation): Promise<WireResponse> {
    const task = this.queue.then(async () => {
      if (this.closed) throw new Error("SDK disposed");
      const raw = await this.send(
        JSON.stringify({ revision: this.current?.revision ?? null, operation }),
      );
      const response = JSON.parse(raw) as WireResponse;
      if (typeof response.ok !== "boolean") throw new Error("invalid response");
      if (!response.ok) throw new Error(response.error ?? "SDK command failed");
      const s = validateSnapshot(response.snapshot);
      if (this.current && BigInt(s.revision) < BigInt(this.current.revision))
        throw new Error("stale response");
      this.current = s;
      for (const listener of this.listeners) listener(s);
      return response;
    });
    this.queue = task.catch(() => {});
    return task;
  }
  async createGame(initial: Position | null = null) {
    return (await this.request({ command: "createGame", initial })).snapshot!;
  }
  async createRecord(
    initial: Position | null = null,
    recordId: string = crypto.randomUUID(),
  ) {
    return (await this.request({ command: "createRecord", initial, recordId }))
      .snapshot!;
  }
  async convertToRecord(recordId: string = crypto.randomUUID()) {
    return (await this.request({ command: "convertToRecord", recordId }))
      .snapshot!;
  }
  async loadJson(text: string) {
    return (await this.request({ command: "loadJson", text })).snapshot!;
  }
  async loadNotation(text: string) {
    return (await this.request({ command: "loadNotation", text })).snapshot!;
  }
  async loadSgf(
    text: string,
    {
      legacy = false,
      index = 0,
      mainlineEnd = false,
    }: { legacy?: boolean; index?: number; mainlineEnd?: boolean } = {},
  ) {
    return (
      await this.request({
        command: "loadSgf",
        text,
        legacy,
        index,
        mainlineEnd,
      })
    ).snapshot!;
  }
  async exportJson() {
    return (await this.request({ command: "exportJson" })).data as ExportResult;
  }
  async exportSgf(standard = false) {
    return (await this.request({ command: "exportSgf", standard }))
      .data as ExportResult;
  }
  async play(at: Point) {
    checkPoint(at);
    return (await this.request({ command: "play", at })).snapshot!;
  }
  async undo() {
    return (await this.request({ command: "undo" })).snapshot!;
  }
  async redo() {
    return (await this.request({ command: "redo" })).snapshot!;
  }
  async setSetupStone(at: Point, cell: Cell, next: Color | null = null) {
    checkPoint(at);
    if (![0, 1, 2].includes(cell)) throw new Error("invalid cell");
    return (await this.request({ command: "setSetupStone", at, cell, next }))
      .snapshot!;
  }
  async inspectMove(at: Point) {
    checkPoint(at);
    return (await this.request({ command: "inspectMove", at }))
      .data as Inspection;
  }
  async getForbiddenPoints() {
    return (await this.request({ command: "getForbiddenPoints" }))
      .data as Snapshot["forbidden"];
  }
  async getSnapshot() {
    return (await this.request({ command: "getSnapshot" })).snapshot!;
  }
  async detectPatterns() {
    const response = await this.request({ command: "getPatterns" });
    const report = validatePatternReport(response.data);
    if (report.revision !== response.snapshot!.revision)
      throw new Error("stale pattern result");
    for (const line of report.patterns) {
      const cell = line.stone === "Black" ? 1 : 2;
      if (
        line.stones.some(
          (p) => response.snapshot!.cells[p[1] * 15 + p[0]] !== cell,
        ) ||
        line.extensions.some(
          (p) => response.snapshot!.cells[p[1] * 15 + p[0]] !== 0,
        )
      )
        throw new Error("inconsistent pattern board");
    }
    return report;
  }
  async isVctAvailable(): Promise<boolean> {
    if (this.closed || !this.vctTransport) return false;
    return this.vctTransport.available().catch(() => false);
  }
  async findVct(options: VctOptions = {}): Promise<VctReport> {
    if (!this.vctTransport) throw new Error("Primla VCT is unavailable");
    const ms = options.timeLimitMs ?? 5000;
    if (!Number.isInteger(ms) || ms < 100 || ms > 30_000)
      throw new Error("VCT timeLimitMs must be between 100 and 30000");
    const snapshot = await this.getSnapshot();
    if (
      snapshot.position.rules !== "Renju" ||
      (snapshot.status !== null && snapshot.status !== "Continue")
    )
      throw new Error("VCT requires a non-terminal Renju position");
    const raw = await this.vctTransport.solve(snapshot, ms);
    await this.queue;
    if (this.closed || this.current?.revision !== snapshot.revision)
      throw new Error("Stale VCT result: position changed");
    const result = JSON.parse(raw) as Omit<VctReport, "revision">;
    if (
      result?.attacker !== snapshot.side ||
      !["Proven", "Likely", "NotFound", "Timeout", "Cancelled", "VerifyFailed"].includes(result.status) ||
      !Array.isArray(result.mainLine) ||
      result.mainLine.length > 225 ||
      typeof result.statusJa !== "string" ||
      typeof result.strategy !== "string" ||
      !(result.verifyError === null || typeof result.verifyError === "string") ||
      !["elapsedMs", "verifyMs", "nodes", "expansions", "vcfCalls", "proofSize"].every((key) => {
        const stat = result.stats?.[key as keyof VctReport["stats"]];
        return Number.isFinite(stat) && stat >= 0;
      })
    )
      throw new Error("Invalid VCT result");
    const used = new Set<number>();
    let next = snapshot.side;
    for (const move of result.mainLine) {
      checkPoint(move.at);
      const point = move.at[1] * 15 + move.at[0];
      if (
        move.stone !== next ||
        snapshot.cells[point] !== 0 ||
        used.has(point) ||
        typeof move.label !== "string" ||
        !(move.kind === null || typeof move.kind === "string")
      )
        throw new Error("Invalid VCT move");
      used.add(point);
      next = next === "Black" ? "White" : "Black";
    }
    return { ...result, revision: snapshot.revision };
  }
  findVcf(options: SearchOptions = {}, signal?: AbortSignal) {
    return this.analyze("vcf", options, signal);
  }
  detectThreats(options: SearchOptions = {}, signal?: AbortSignal) {
    return this.analyze("threats", options, signal);
  }
  findVcfVariations(options: SearchOptions = {}, signal?: AbortSignal) {
    return this.analyze("vcfVariations", options, signal);
  }
  cancelAnalysis() {
    this.activeAnalysis?.abort();
  }
  private async analyze(
    kind: AnalysisKind,
    options: SearchOptions,
    signal?: AbortSignal,
  ) {
    if (!this.analyzeTransport)
      throw new Error("Analysis transport unavailable");
    if (this.activeAnalysis) throw new Error("An analysis is already running");
    const depth = options.maxDepth ?? 31,
      ms = options.timeLimitMs ?? 1000;
    if (
      !Number.isInteger(depth) ||
      depth < 1 ||
      depth > 225 ||
      !Number.isInteger(ms) ||
      ms < 1 ||
      ms > 30000 ||
      !Number.isInteger(options.maxVariations ?? 128) ||
      (options.maxVariations ?? 128) < 1 ||
      (options.maxVariations ?? 128) > 512
    )
      throw new Error("Invalid analysis limits");
    const controller = new AbortController();
    this.activeAnalysis = controller;
    const cancel = () => controller.abort();
    signal?.addEventListener("abort", cancel, { once: true });
    if (signal?.aborted) controller.abort();
    try {
      if (controller.signal.aborted) throw aborted();
      const snapshot = await this.getSnapshot();
      if (controller.signal.aborted) throw aborted();
      const response = JSON.parse(
        await this.analyzeTransport(
          JSON.stringify({
            revision: snapshot.revision,
            position: snapshot.position,
            kind,
            options: { ...options, maxDepth: depth, timeLimitMs: ms },
          }),
          controller.signal,
        ),
      ) as AnalysisResponse;
      if (controller.signal.aborted) throw aborted();
      if (!response.ok) throw new Error(response.error ?? "Analysis failed");
      const report = validateAnalysisReport(response.report);
      if (
        report.kind !== kind ||
        report.attacker !== (options.attacker ?? snapshot.side) ||
        report.revision !== snapshot.revision ||
        this.current?.revision !== snapshot.revision
      )
        throw new Error("Stale analysis result: position changed");
      if (
        [...report.pv, ...report.variations.flat()].some(
          (m) => snapshot.cells[m.at[1] * 15 + m.at[0]] !== 0,
        ) ||
        report.threats.some((p) => snapshot.cells[p[1] * 15 + p[0]] !== 0)
      )
        throw new Error("Analysis overlaps occupied points");
      return report;
    } finally {
      signal?.removeEventListener("abort", cancel);
      if (this.activeAnalysis === controller) this.activeAnalysis = undefined;
    }
  }
  async selectNode(node: NodeId, strict = false) {
    decimal(node);
    return (await this.request({ command: "selectNode", node, strict }))
      .snapshot!;
  }
  async appendVariation(parent: NodeId, action: Action | null) {
    decimal(parent);
    return (await this.request({ command: "appendVariation", parent, action }))
      .snapshot!;
  }
  async removeVariation(node: NodeId) {
    decimal(node);
    return (await this.request({ command: "removeVariation", node })).snapshot!;
  }
  async promoteMainline(node: NodeId) {
    decimal(node);
    return (await this.request({ command: "promoteMainline", node })).snapshot!;
  }
  async updateAnnotation(node: NodeId, patch: AnnotationPatch) {
    decimal(node);
    return (await this.request({ command: "updateAnnotation", node, patch }))
      .snapshot!;
  }
  async getRecordTree() {
    return (await this.request({ command: "getRecordTree" })).data as RecordDto;
  }
  dispose() {
    this.cancelAnalysis();
    return (this.disposal ??= (async () => {
      await this.saveQueue;
      await this.queue;
      this.closed = true;
      this.listeners.clear();
      await this.close();
    })());
  }
}
export interface WasmModule {
  default: (input?: unknown) => Promise<unknown>;
  WasmSession: new () => { command: (r: string) => string; free: () => void };
  analyze_tactics: (request: string) => string;
}
// Share initialization, never game state. Concurrent wasm-bindgen initialization
// must not replace the module's memory after a session has been allocated.
const wasmInitializations = new WeakMap<WasmModule, Promise<unknown>>();
export async function createWasmSdk(
  options: {
    moduleUrl?: string;
    load?: () => Promise<WasmModule>;
    initInput?: unknown;
    workerUrl?: string;
  } = {},
) {
  try {
    const module = (await (options.load
      ? options.load()
      : import(
          /* @vite-ignore */ options.moduleUrl ?? "/wasm/renju_wasm.js"
        ))) as WasmModule;
    let initialization = wasmInitializations.get(module);
    if (!initialization) {
      initialization = module.default(options.initInput);
      wasmInitializations.set(module, initialization);
    }
    try {
      await initialization;
    } catch (error) {
      wasmInitializations.delete(module);
      throw error;
    }
    const session = new module.WasmSession();
    const sdk = new RenjuSdk(
      async (r) => session.command(r),
      () => session.free(),
      typeof Worker === "undefined"
        ? async (request, signal) => {
            if (signal.aborted) throw aborted();
            return module.analyze_tactics(request);
          }
        : workerAnalysis(
            new URL(
              options.workerUrl ?? "/wasm/tactics-worker.js",
              location.href,
            ).href,
            new URL(options.moduleUrl ?? "/wasm/renju_wasm.js", location.href)
              .href,
          ),
    );
    try {
      return await sdk.initialize();
    } catch (e) {
      session.free();
      throw e;
    }
  } catch (e) {
    throw new Error(`WASM initialization failed: ${String(e)}`);
  }
}
export type TauriInvoke = <T>(
  command: string,
  args?: Record<string, unknown>,
) => Promise<T>;
export async function createTauriSdk(
  options: { invoke?: TauriInvoke; sessionId?: string } = {},
) {
  const invoke =
    options.invoke ??
    (globalThis as unknown as { __TAURI__?: { core: { invoke: TauriInvoke } } })
      .__TAURI__?.core.invoke;
  if (!invoke) throw new Error("Tauri runtime unavailable");
  const sessionId = options.sessionId ?? crypto.randomUUID();
  const sdk = new RenjuSdk(
    (r) => invoke<string>("renju_command", { sessionId, request: r }),
    () => invoke<void>("renju_close_session", { sessionId }),
    (request, signal) =>
      new Promise((resolve, reject) => {
        if (signal.aborted) {
          reject(aborted());
          return;
        }
        const jobId = crypto.randomUUID();
        const cancel = () => {
          void invoke<void>("renju_cancel_analysis", {
            sessionId,
            jobId,
          }).catch(() => {});
          reject(aborted());
        };
        signal.addEventListener("abort", cancel, { once: true });
        void invoke<string>("renju_analyze", { sessionId, jobId, request })
          .then(resolve, reject)
          .finally(() => signal.removeEventListener("abort", cancel));
      }),
    {
      available: () => invoke<boolean>("renju_vct_available"),
      solve: (snapshot, timeMs) =>
        invoke<string>("renju_find_vct", {
          cells: snapshot.cells,
          side: snapshot.side,
          timeMs,
        }),
    },
  );
  try {
    return await sdk.initialize();
  } catch (e) {
    await invoke<void>("renju_close_session", { sessionId });
    throw e;
  }
}
