import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import {
  createWasmSdk,
  type WasmModule,
} from "../packages/renju-sdk-ts/src/index";
import {
  renderBoardSvg,
  createBoardImage,
  tauriImageOutput,
} from "../packages/renju-ui/src/image";
test("shared SVG renderer escapes labels, rejects external resources and omits stale analysis", async () => {
  const module = (await import(
    pathToFileURL(resolve("examples/basic-viewer/public/wasm/renju_wasm.js"))
      .href
  )) as WasmModule;
  const sdk = await createWasmSdk({
    load: async () => module,
    initInput: {
      module_or_path: readFileSync(
        "examples/basic-viewer/public/wasm/renju_wasm_bg.wasm",
      ),
    },
  });
  const props = {
    snapshot: await sdk.getSnapshot(),
    geometry: sdk.geometry,
    interaction: "readonly" as const,
    markers: [
      { at: [1, 3] as const, text: "<script>& href=x url(foo)", color: null },
    ],
  };
  const svg = renderBoardSvg(props, 640);
  assert.match(svg, /xmlns="http:\/\/www.w3.org\/2000\/svg"/);
  assert.match(svg, /&lt;script&gt;/);
  assert.doesNotMatch(svg, /<script>/);
  assert.throws(
    () =>
      renderBoardSvg(
        { ...props, theme: { board: "url(https://example.invalid/image)" } },
        640,
      ),
    /External resources/,
  );
  assert.throws(() => renderBoardSvg(props, 4097), /size/);
  const stale = renderBoardSvg({
    ...props,
    analysis: {
      revision: "999",
      kind: "vcf",
      attacker: "Black",
      status: "found",
      pv: [{ at: [1, 3], stone: "Black" }],
      threats: [],
      variations: [],
    },
  });
  assert.doesNotMatch(stale, /data-vcf-move/);
  const image = await createBoardImage(props, { format: "svg", pixels: 640 });
  assert.equal(image.revision, props.snapshot.revision);
  assert.equal(image.width, 640);
  assert.match(await image.blob.text(), /&lt;script&gt;/);
  const commands: string[] = [];
  const output = tauriImageOutput(async <T>(command: string) => {
    commands.push(command);
    return "cancelled" as T;
  });
  assert.equal(await output.save(image), "cancelled");
  assert.deepEqual(commands, ["renju_save_board_image"]);
  await assert.rejects(output.copy(Promise.resolve(image)), /PNG/);
  assert.equal(commands.length, 1);
  await sdk.dispose();
});
