import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { spawnSync } from "node:child_process";
import {
  createWasmSdk,
  browserWorkspaceStorage,
  type WasmModule,
  type WorkspaceStorage,
  type Puzzle,
} from "../packages/renju-sdk-ts/src/index";
async function sdk() {
  const module = (await import(
    pathToFileURL(resolve("examples/basic-viewer/public/wasm/renju_wasm.js"))
      .href
  )) as WasmModule;
  return createWasmSdk({
    load: async () => module,
    initInput: {
      module_or_path: readFileSync(
        "examples/basic-viewer/public/wasm/renju_wasm_bg.wasm",
      ),
    },
  });
}
test("portable position, puzzle, backup and editing actual WASM/native parity", async () => {
  const module = (await import(
    pathToFileURL(resolve("examples/basic-viewer/public/wasm/renju_wasm.js"))
      .href
  )) as WasmModule;
  await module.default({
    module_or_path: readFileSync(
      "examples/basic-viewer/public/wasm/renju_wasm_bg.wasm",
    ),
  });
  const session = new module.WasmSession();
  const ops = [
    { command: "createRecord", initial: null, recordId: "r" },
    { command: "play", at: [1, 3] },
    { command: "updateAnnotation", node: "1", patch: { comment: "keep" } },
    { command: "editUndo" },
    { command: "editRedo" },
    { command: "exportPosition", orientation: 3 },
    { command: "captureDocument" },
    { command: "getEditingState" },
  ];
  const requests = ops.map((operation) =>
    JSON.stringify({ revision: null, operation }),
  );
  const native = spawnSync(resolve("target/debug/examples/wire.exe"), [], {
    input: requests.join("\n") + "\n",
    encoding: "utf8",
  });
  assert.equal(native.status, 0, native.stderr);
  const lines = native.stdout.trim().split(/\r?\n/);
  requests.forEach((r, i) =>
    assert.deepEqual(JSON.parse(session.command(r)), JSON.parse(lines[i])),
  );
  session.free();
});
test("multiple solutions, orientation mapping and partial answers stay unknown", async () => {
  const s = await sdk();
  await s.createRecord(null, "solutions");
  await s.play([1, 3]);
  await s.undo();
  await s.play([4, 6]);
  const record = await s.getRecordTree();
  await s.selectNode(record.tree.root);
  const position = JSON.parse((await s.exportPosition()).text);
  const p: Puzzle = {
    format: "renju-puzzle",
    schemaVersion: 1,
    id: "p",
    initial: position,
    solver: "Black",
    goal: { kind: "firstMove" },
    solutions: record,
    acceptedNodes: ["1", "2"],
    answersComplete: true,
    evidence: {
      method: "authored",
      status: "authored",
      author: "test",
      maxDepth: null,
      timeLimitMs: null,
    },
  };
  const text = JSON.stringify(p);
  await s.validatePuzzle(text);
  for (let o = 0; o < 8; o++) {
    const index = s.geometry.forward[o][3 * 15 + 1];
    const r = await s.checkPuzzleAnswer(
      text,
      [{ at: [index % 15, Math.floor(index / 15)], stone: "Black" }],
      o,
    );
    assert.equal(r.status, "accepted");
  }
  assert.equal(
    (await s.checkPuzzleAnswer(text, [{ at: [0, 0], stone: "Black" }])).status,
    "mismatch",
  );
  p.evidence.method = "vcfVariations";
  p.evidence.status = "partial";
  p.answersComplete = false;
  assert.equal(
    (
      await s.checkPuzzleAnswer(JSON.stringify(p), [
        { at: [0, 0], stone: "Black" },
      ])
    ).status,
    "unknown",
  );
  await s.selectNode("1");
  const results = await s.searchRecords([record]);
  assert.equal(results.length, 1);
  assert.equal(results[0].source.nodeId, "1");
  await s.dispose();
});
test("save failures and races keep dirty state; backups preserve game redo", async () => {
  const s = await sdk();
  await s.play([1, 3]);
  await s.play([2, 5]);
  await s.undo();
  const data = new Map<string, string>();
  let release!: () => void;
  let started!: () => void;
  const ready = new Promise<void>((r) => {
    started = r;
  });
  const slow: WorkspaceStorage = {
    async read(k) {
      return data.get(k) ?? null;
    },
    async write(k, text) {
      started();
      await new Promise<void>((r) => {
        release = r;
      });
      data.set(k, text);
    },
    async remove(k) {
      data.delete(k);
    },
  };
  const saving = s.saveWorkspace(slow, "race");
  await ready;
  await s.play([4, 6]);
  release();
  assert.equal((await saving).current, false);
  assert.equal((await s.getEditingState()).dirty, true);
  const failure: WorkspaceStorage = {
    ...slow,
    async write() {
      throw Error("disk full");
    },
  };
  await assert.rejects(s.saveWorkspace(failure, "fail"), /disk full/);
  assert.equal((await s.getEditingState()).dirty, true);
  const memory: WorkspaceStorage = {
    ...slow,
    async write(k, t) {
      data.set(k, t);
    },
  };
  await s.undo();
  await s.saveWorkspace(memory, "current");
  assert.equal((await s.getEditingState()).dirty, false);
  const restored = await sdk();
  await restored.loadWorkspace(memory, "current");
  assert.equal((await restored.getSnapshot()).capabilities.redo, true);
  await restored.redo();
  assert.equal((await restored.getSnapshot()).cells[6 * 15 + 4], 2);
  await Promise.all([s.dispose(), restored.dispose()]);
});
test("browser storage isolates keys and keeps previous revision", async () => {
  const values = new Map<string, string>();
  const fake = {
    getItem: (k: string) => values.get(k) ?? null,
    setItem: (k: string, v: string) => {
      values.set(k, v);
    },
    removeItem: (k: string) => {
      values.delete(k);
    },
  } as Storage;
  const storage = browserWorkspaceStorage(fake);
  await storage.write("test", "one");
  await storage.write("test", "two");
  assert.equal(await storage.read("test", true), "one");
  assert.equal(await storage.read("test"), "two");
  await assert.rejects(storage.write("../escape", "bad"), /key/);
  await storage.remove("test");
  assert.equal(values.size, 0);
});
