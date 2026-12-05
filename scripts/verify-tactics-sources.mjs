// Read-only: verify this task's reference projects and preserved source snapshots.
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import assert from "node:assert/strict";
import { join } from "node:path";
const [sourceRoot] = process.argv.slice(2);
const root = "crates/renju-tactics/tests/reference/";
for (const name of ["provenance.json", "creator-provenance.json"]) {
  const data = JSON.parse(readFileSync(root + name, "utf8"));
  for (const entry of Array.isArray(data) ? data : [data]) {
    const hash = (p) =>
      createHash("sha256").update(readFileSync(p)).digest("hex");
    if (sourceRoot) {
      assert.equal(
        hash(join(sourceRoot, entry.file)),
        entry.sha256,
        `reference source changed: ${entry.file}`,
      );
    }
    const saved = name === "creator-provenance.json"
      ? "creator_solver.rs"
      : entry.file.split("/").at(-1);
    assert.equal(
      hash(root + saved),
      entry.sha256,
      `preserved snapshot changed: ${saved}`,
    );
  }
}
console.log(sourceRoot
  ? "Original sources and preserved snapshots match their SHA-256 hashes."
  : "Preserved snapshots match their SHA-256 hashes.");
