import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
import {
  createWasmSdk,
  createTauriSdk,
  RenjuSdk,
  validateSnapshot,
  validateGeometry,
  validatePatternReport,
  validateAnalysisReport,
  type WasmModule,
  type Operation,
} from "../packages/renju-sdk-ts/src/index";
const wasmUrl = pathToFileURL(
  resolve("examples/basic-viewer/public/wasm/renju_wasm.js"),
).href;
const load = async () => (await import(wasmUrl)) as WasmModule;
const wasm = () =>
  createWasmSdk({
    load,
    initInput: {
      module_or_path: readFileSync(
        "examples/basic-viewer/public/wasm/renju_wasm_bg.wasm",
      ),
    },
  });

test("tactics real WASM/native parity, separate variations, cancellation and limits", async () => {
  const sdk = await wasm();
  await sdk.loadSgf(
    readFileSync("examples/basic-viewer/public/vcf-variations.sgf", "utf8"),
  );
  const before = await sdk.getSnapshot();
  const single = await sdk.findVcf();
  assert.equal(single.status, "found");
  assert.equal(single.pv.length, 1);
  assert.equal(single.variations.length, 0);
  const all = await sdk.findVcfVariations();
  assert.equal(all.variations.length, 2);
  assert.equal(all.pv.length, 0);
  assert.deepEqual((await sdk.getSnapshot()).position, before.position);
  const capped = await sdk.findVcfVariations({ maxVariations: 1 });
  assert.equal(capped.status, "partial");
  assert.equal(capped.variations.length, 1);
  await assert.rejects(sdk.findVcf({ maxDepth: 0 }), /limits/);
  const cancelled = new AbortController();
  cancelled.abort();
  await assert.rejects(sdk.findVcf({}, cancelled.signal), {
    name: "AbortError",
  });
  const module = await load();
  const requests = ["vcf", "vcfVariations"].map((kind) =>
    JSON.stringify({
      revision: before.revision,
      position: before.position,
      kind,
      options: { maxDepth: 9, timeLimitMs: 10000 },
    }),
  );
  const native = spawnSync(
    resolve("target/debug/examples/analysis-wire.exe"),
    [],
    { input: requests.join("\n") + "\n", encoding: "utf8" },
  );
  assert.equal(native.status, 0, native.stderr);
  const lines = native.stdout.trim().split(/\r?\n/);
  assert.equal(lines.length, 2);
  requests.forEach((request, i) =>
    assert.deepEqual(
      JSON.parse(module.analyze_tactics(request)),
      JSON.parse(lines[i]),
    ),
  );
  assert.equal(JSON.parse(module.analyze_tactics("{}")).ok, false);
  await sdk.dispose();
});
test("tactical results reject stale revisions and malformed variations", async () => {
  const module = await load();
  await module.default({
    module_or_path: readFileSync(
      "examples/basic-viewer/public/wasm/renju_wasm_bg.wasm",
    ),
  });
  const session = new module.WasmSession();
  let finish!: (r: string) => void;
  let input = "";
  let started!: () => void;
  const ready = new Promise<void>((r) => {
    started = r;
  });
  const sdk = await new RenjuSdk(
    async (r) => session.command(r),
    () => session.free(),
    async (r) => {
      input = r;
      started();
      return new Promise<string>((resolve) => {
        finish = resolve;
      });
    },
  ).initialize();
  const pending = sdk.findVcf();
  await ready;
  await sdk.play([7, 7]);
  finish(module.analyze_tactics(input));
  await assert.rejects(pending, /Stale analysis/);
  assert.equal((await sdk.getSnapshot()).cells[112], 1);
  assert.throws(
    () =>
      validateAnalysisReport({
        revision: "1",
        kind: "vcfVariations",
        attacker: "Black",
        status: "found",
        pv: [],
        threats: [],
        variations: [[{ at: [15, 0], stone: "Black" }]],
      }),
    /coordinate/,
  );
  await sdk.dispose();
});

test("concurrent first initialization allocates independent sessions safely", async () => {
  const module = (await import(wasmUrl + "?concurrent")) as WasmModule;
  const initInput = {
    module_or_path: readFileSync(
      "examples/basic-viewer/public/wasm/renju_wasm_bg.wasm",
    ),
  };
  const [a, b] = await Promise.all([
    createWasmSdk({ load: async () => module, initInput }),
    createWasmSdk({ load: async () => module, initInput }),
  ]);
  await a.play([0, 0]);
  await b.play([14, 14]);
  assert.equal((await a.getSnapshot()).cells[224], 0);
  assert.equal((await b.getSnapshot()).cells[0], 0);
  await Promise.all([a.dispose(), a.dispose(), b.dispose()]);
});
test("game to record conversion preserves cursor, initial setup, history and undone continuation", async () => {
  const sdk = await wasm();
  await sdk.play([7, 7]);
  await sdk.play([7, 8]);
  await sdk.undo();
  const before = await sdk.getSnapshot();
  await sdk.convertToRecord("converted");
  const after = await sdk.getSnapshot();
  assert.deepEqual(after.cells, before.cells);
  assert.deepEqual(after.move_numbers, before.move_numbers);
  assert.equal(after.node_id, "1");
  assert.equal(after.record_id, "converted");
  await sdk.redo();
  assert.equal((await sdk.getSnapshot()).cells[127], 2);
  await sdk.dispose();
});
test("real WASM and native Tauri SessionStore return identical wire results", async () => {
  const module = await load();
  await module.default({
    module_or_path: readFileSync(
      "examples/basic-viewer/public/wasm/renju_wasm_bg.wasm",
    ),
  });
  const session = new module.WasmSession();
  const commands: Operation[] = [
    { command: "getGeometry" },
    { command: "getPatterns" },
    { command: "play", at: [7, 7] },
    { command: "play", at: [7, 8] },
    { command: "undo" },
    { command: "redo" },
    { command: "convertToRecord", recordId: "converted-parity" },
    { command: "createRecord", initial: null, recordId: "parity" },
    { command: "setSetupStone", at: [5, 5], cell: 1, next: "White" },
    { command: "play", at: [6, 6] },
    { command: "appendVariation", parent: "1", action: null },
    {
      command: "updateAnnotation",
      node: "3",
      patch: { comment: "共有", extensions: { future: { test: true } } },
    },
    { command: "promoteMainline", node: "3" },
    { command: "selectNode", node: "1", strict: false },
    { command: "play", at: [6, 5] },
    { command: "getPatterns" },
    { command: "getRecordTree" },
    { command: "exportJson" },
    { command: "exportSgf", standard: false },
    { command: "exportSgf", standard: true },
    { command: "removeVariation", node: "4" },
    { command: "play", at: [5, 5] },
    { command: "loadJson", text: "not json" },
    { command: "loadNotation", text: "h8I9 j10" },
    { command: "loadNotation", text: "h8h8" },
    {
      command: "loadSgf",
      text: "(;GM[4]SZ[15];B[hh](;W[ig])(;W[hi]))",
      legacy: false,
      index: 0,
      mainlineEnd: true,
    },
    { command: "getSnapshot" },
  ];
  const requests = commands.map((operation) =>
    JSON.stringify({ revision: null, operation }),
  );
  const expected = requests.map((r) => JSON.parse(session.command(r)));
  session.free();
  const native = spawnSync(
    resolve(
      `target/debug/examples/wire${process.platform === "win32" ? ".exe" : ""}`,
    ),
    {
      input: requests.join("\n") + "\n",
      encoding: "utf8",
    },
  );
  assert.equal(native.status, 0, native.stderr);
  assert.deepEqual(
    native.stdout
      .trim()
      .split(/\r?\n/)
      .map((line) => JSON.parse(line)),
    expected,
  );
});
test("real WASM current-board patterns, query purity, both colors and boundary validation", async () => {
  const sdk = await wasm();
  await sdk.loadSgf(
    readFileSync("examples/basic-viewer/public/patterns.sgf", "utf8"),
  );
  const before = await sdk.getSnapshot();
  const report = await sdk.detectPatterns();
  assert.equal(report.revision, before.revision);
  assert.deepEqual(await sdk.getSnapshot(), before);
  assert.deepEqual(
    new Set(report.patterns.map((p) => p.kind)),
    new Set(["five", "straightFour", "four", "openThree", "two"]),
  );
  assert.ok(report.patterns.some((p) => p.stone === "Black"));
  assert.ok(report.patterns.some((p) => p.stone === "White"));
  assert.throws(() =>
    validatePatternReport({
      revision: "1",
      patterns: [
        {
          kind: "two",
          stone: "Black",
          stones: [
            [1, 1],
            [99, 1],
          ],
          extensions: [],
        },
      ],
    }),
  );
  await sdk.setSetupStone([3, 1], 0);
  const next = await sdk.detectPatterns();
  assert.notEqual(next.revision, report.revision);
  assert.ok(
    !next.patterns.some(
      (p) => p.kind === "five" && p.stones.some(([x, y]) => x === 3 && y === 1),
    ),
  );
  await sdk.dispose();
});
test("real WASM independent sessions, async queue, validation, annotation and record roundtrip", async () => {
  const a = await wasm(),
    b = await wasm();
  await Promise.all([a.play([7, 7]), a.play([7, 8]), a.play([8, 8])]);
  assert.equal((await a.getSnapshot()).revision, "3");
  assert.equal((await b.getSnapshot()).cells[112], 0);
  await assert.rejects(a.play([7, 7]));
  await assert.rejects(a.play([99, 0]));
  assert.equal((await a.getSnapshot()).revision, "3");
  await a.undo();
  await a.redo();
  await a.loadJson(
    readFileSync("examples/basic-viewer/public/demo.json", "utf8"),
  );
  const original = (await a.exportJson()).text;
  const sgf = await a.exportSgf();
  assert.equal(sgf.losses.length, 0);
  assert.ok((await a.exportSgf(true)).losses.length > 0);
  await a.loadSgf(sgf.text);
  assert.deepEqual(
    JSON.parse((await a.exportJson()).text),
    JSON.parse(original),
  );
  await a.updateAnnotation("0", { comment: "変更" });
  const record = await a.getRecordTree();
  assert.equal(record.tree.nodes["0"].annotations.comment, "変更");
  assert.equal(record.tree.nodes["0"].annotations.candidates.length, 1);
  assert.ok(record.tree.nodes["0"].annotations.sdkBoard);
  assert.ok(record.metadata.opening);
  await a.setSetupStone([2, 2], 2);
  const setup = await a.getSnapshot();
  assert.equal(setup.cells[32], 2);
  assert.equal(setup.move_numbers.length, 0);
  await a.undo();
  assert.equal((await a.getSnapshot()).cells[32], 0);
  const invalid = { ...setup, cells: [9, ...setup.cells.slice(1)] };
  assert.throws(() => validateSnapshot(invalid));
  assert.throws(() => validateGeometry({ forward: [] }));
  await a.dispose();
  await assert.rejects(a.getSnapshot());
  await b.dispose();
});
test("IDs beyond Number.MAX_SAFE_INTEGER remain exact strings", async () => {
  const sdk = await wasm();
  const raw = JSON.parse(
    readFileSync("examples/basic-viewer/public/demo.json", "utf8"),
  );
  const t = raw.record.tree;
  const big = "9007199254740993";
  t.nodes[big] = { ...t.nodes["0"], id: big, parent: null, children: [] };
  t.nodes = { [big]: t.nodes[big] };
  t.root = big;
  t.next = "9007199254740994";
  await sdk.loadJson(JSON.stringify(raw));
  assert.equal((await sdk.getSnapshot()).node_id, big);
  await sdk.appendVariation(big, null);
  assert.equal((await sdk.getSnapshot()).node_id, "9007199254740994");
  assert.equal((await sdk.getRecordTree()).tree.next, "9007199254740995");
  await sdk.dispose();
});
test("safe initialization errors and stale response rejection", async () => {
  await assert.rejects(
    createWasmSdk({
      load: async () => {
        throw Error("missing wasm");
      },
    }),
    /initialization failed/,
  );
  await assert.rejects(createTauriSdk(), /unavailable/);
  const real = await wasm();
  const s = await real.getSnapshot();
  let count = 0;
  const fake = new RenjuSdk(async () =>
    JSON.stringify({
      ok: true,
      snapshot: { ...s, revision: count++ === 0 ? "9" : "8" },
      data: null,
      error: null,
    }),
  );
  await fake.getSnapshot();
  await assert.rejects(fake.getSnapshot(), /stale/);
  await real.dispose();
});

test("Primla VCT forwards the SDK position and rejects a stale result", async () => {
  const module = await load();
  await module.default({
    module_or_path: readFileSync(
      "examples/basic-viewer/public/wasm/renju_wasm_bg.wasm",
    ),
  });
  const session = new module.WasmSession();
  let finish!: (result: string) => void;
  let start!: (args: Record<string, unknown>) => void;
  const requested = new Promise<Record<string, unknown>>((resolve) => {
    start = resolve;
  });
  const sdk = await createTauriSdk({
    invoke: async <T>(command: string, args?: Record<string, unknown>) => {
      switch (command) {
        case "renju_command":
          return session.command(args!.request as string) as T;
        case "renju_vct_available":
          return true as T;
        case "renju_find_vct":
          start(args!);
          return (await new Promise<string>((resolve) => {
            finish = resolve;
          })) as T;
        case "renju_close_session":
          session.free();
          return undefined as T;
        default:
          throw new Error(`Unexpected command: ${command}`);
      }
    },
  });
  try {
    assert.equal(await sdk.isVctAvailable(), true);
    const before = await sdk.getSnapshot();
    const pending = sdk.findVct({ timeLimitMs: 1500 });
    assert.deepEqual(await requested, {
      cells: before.cells,
      side: before.side,
      timeMs: 1500,
    });
    await sdk.play([7, 7]);
    const stale = assert.rejects(pending, /Stale VCT result/);
    finish("{}");
    await stale;
  } finally {
    await sdk.dispose();
  }
  const browser = await wasm();
  try {
    assert.equal(await browser.isVctAvailable(), false);
    await assert.rejects(browser.findVct(), /unavailable/);
  } finally {
    await browser.dispose();
  }
});
