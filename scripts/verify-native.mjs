// Connect to the demo's opt-in WebView2 debugging port, never a user's browser.
import { chromium, expect } from "@playwright/test";
import assert from "node:assert/strict";
import { mkdir, readFile } from "node:fs/promises";
import { execFileSync } from "node:child_process";
let browser;
for (let i = 0; i < 40; i++) {
  try {
    browser = await chromium.connectOverCDP("http://127.0.0.1:9223");
    break;
  } catch {
    await new Promise((r) => setTimeout(r, 500));
  }
}
assert.ok(browser, "demo WebView2 did not expose the test port");
try {
  const pages = browser.contexts().flatMap((c) => c.pages());
  const page =
    pages.find(
      (p) =>
        p.url().includes("tauri.localhost") || p.url().includes("tauri://"),
    ) ?? pages[0];
  assert.ok(page, "missing native window");
  await page.getByRole("gridcell").first().waitFor();
  assert.match(await page.locator("header").innerText(), /Tauri \/ Rust/);
  await page.locator('[data-at="7,7"]').click();
  await expect(page.locator("[data-stone]")).toHaveCount(1);
  await page.getByRole("button", { name: "← 戻る", exact: true }).click();
  await expect(page.locator("[data-stone]")).toHaveCount(0);
  await page.getByRole("button", { name: "進む →", exact: true }).click();
  await expect(page.locator("[data-stone]")).toHaveCount(1);
  await page.getByLabel("操作モード").selectOption("setup");
  await page.getByLabel("配置する石").selectOption("2");
  await page.locator('[data-at="5,5"]').click();
  await page.waitForFunction(
    () => document.querySelectorAll("[data-stone]").length === 2,
  );
  await page.getByRole("button", { name: "研究例を開く", exact: true }).click();
  await page.locator("[data-candidate]").waitFor();
  assert.equal(await page.locator("[data-arrow]").count(), 1);
  await page.locator('[data-node="3"]').click();
  await page.getByLabel("コメント", { exact: true }).fill("native smoke test");
  await page.getByRole("button", { name: "コメント保存", exact: true }).click();
  await page.getByRole("button", { name: "標準SGF保存", exact: true }).click();
  await page.getByTestId("export-losses").locator("li").first().waitFor();
  await page.getByRole("button", { name: "閉じる", exact: true }).click();
  const invoke = (command, args) => window.__TAURI__.core.invoke(command, args);
  const checks = await page.evaluate(async () => {
    const send = async (id, operation) =>
      JSON.parse(
        await window.__TAURI__.core.invoke("renju_command", {
          sessionId: id,
          request: JSON.stringify({ revision: null, operation }),
        }),
      );
    const a = await send("native-a", { command: "play", at: [1, 1] });
    const b = await send("native-b", { command: "getSnapshot" });
    const exported = await send("native-a", {
      command: "exportSgf",
      standard: false,
    });
    await send("native-a", {
      command: "loadSgf",
      text: exported.data.text,
      legacy: false,
      index: 0,
    });
    const tree = await send("native-a", { command: "getRecordTree" });
    await window.__TAURI__.core.invoke("renju_close_session", {
      sessionId: "native-a",
    });
    await window.__TAURI__.core.invoke("renju_close_session", {
      sessionId: "native-b",
    });
    return {
      a: a.snapshot.cells[16],
      b: b.snapshot.cells[16],
      nodes: Object.keys(tree.data.tree.nodes).length,
    };
  });
  assert.deepEqual(checks, { a: 1, b: 0, nodes: 2 });
  await page.getByLabel("棋譜ファイル", { exact: true }).setInputFiles({
    name: "demo.json",
    mimeType: "application/json",
    buffer: await readFile("examples/basic-viewer/public/demo.json"),
  });
  await page.locator("[data-candidate]").waitFor();
  await page
    .getByRole("button", { name: "連形の例を開く", exact: true })
    .click();
  for (const kind of ["five", "straightFour", "four", "openThree", "two"])
    await page.locator(`[data-pattern="${kind}"]`).first().waitFor();
  await page.getByRole("checkbox", { name: "四を表示", exact: true }).uncheck();
  await expect(page.locator('[data-pattern="four"]')).toHaveCount(0);
  await page.getByRole("button", { name: "すべて表示", exact: true }).click();
  await page.locator('[data-pattern="four"]').first().waitFor();
  await page
    .getByRole("button", { name: "余詰の例を開く", exact: true })
    .click();
  await page.getByRole("button", { name: "通常VCF探索", exact: true }).click();
  await expect(page.getByTestId("analysis-status")).toHaveText("発見");
  await expect(page.locator("[data-vcf-move]")).toHaveCount(1);
  await page
    .getByRole("button", { name: "VCF（余詰）探索", exact: true })
    .click();
  await expect(page.getByLabel("余詰の手順").locator("option")).toHaveCount(2);
  await page.getByLabel("余詰の手順").selectOption("1");
  await page.getByLabel("画像サイズ").selectOption("640");
  await page
    .getByRole("button", { name: "画像をクリップボードにコピー", exact: true })
    .click();
  await expect(
    page.getByText("盤面画像をクリップボードにコピーしました", { exact: true }),
  ).toBeVisible();
  const clipboard = execFileSync(
    "powershell",
    [
      "-NoProfile",
      "-STA",
      "-Command",
      'Add-Type -AssemblyName System.Windows.Forms; $sdkTestImage = [System.Windows.Forms.Clipboard]::GetImage(); if ($null -eq $sdkTestImage) { throw "Missing clipboard image" }; Write-Output "$($sdkTestImage.Width)x$($sdkTestImage.Height)"; $sdkTestImage.Dispose()',
    ],
    { encoding: "utf8" },
  ).trim();
  assert.equal(clipboard, "640x640");
  const persisted = await page.evaluate(async () => {
    const invoke = window.__TAURI__.core.invoke;
    const key = "verify-" + crypto.randomUUID();
    try {
      const response = JSON.parse(
        await invoke("renju_command", {
          sessionId: "native-storage-test",
          request: JSON.stringify({
            revision: null,
            operation: { command: "captureDocument" },
          }),
        }),
      );
      const text = response.data.text;
      await invoke("renju_workspace_storage", {
        operation: "write",
        key,
        text,
        previous: false,
      });
      await invoke("renju_workspace_storage", {
        operation: "write",
        key,
        text,
        previous: false,
      });
      const saved = await invoke("renju_workspace_storage", {
        operation: "read",
        key,
        text: null,
        previous: false,
      });
      const backup = await invoke("renju_workspace_storage", {
        operation: "read",
        key,
        text: null,
        previous: true,
      });
      return saved === text && backup === text;
    } finally {
      await invoke("renju_workspace_storage", {
        operation: "remove",
        key,
        text: null,
        previous: false,
      });
      await invoke("renju_close_session", { sessionId: "native-storage-test" });
    }
  });
  assert.equal(persisted, true);
  await mkdir("test-output", { recursive: true });
  await page.screenshot({
    path: "test-output/native-vcf-variations.png",
    fullPage: true,
  });
  await page
    .getByRole("button", { name: "Threatの例を開く", exact: true })
    .click();
  await page.getByLabel("探索時間").fill("10000");
  await page.getByRole("button", { name: "Threat検出", exact: true }).click();
  await expect(page.locator('[data-threat="6,7"]')).toBeVisible({
    timeout: 30000,
  });
  await page.screenshot({
    path: "test-output/native-threats.png",
    fullPage: true,
  });
  await page.getByRole("button", { name: "Threat検出", exact: true }).click();
  await page.getByRole("button", { name: "探索を中止", exact: true }).click();
  await expect(page.getByTestId("analysis-status")).toHaveText("中止");
  await expect(page.locator("[data-threat]")).toHaveCount(0);
  await mkdir("test-output", { recursive: true });
  await page.screenshot({
    path: "test-output/native-demo.png",
    fullPage: true,
  });
  console.log(
    "Native WebView2: records, tactics, native PNG clipboard (640x640), workspace disk/previous backup and cleanup passed.",
  );
} finally {
  await browser.close();
}
