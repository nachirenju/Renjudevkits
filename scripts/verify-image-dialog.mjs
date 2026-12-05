// Interactive OS-dialog regression. Use Computer Use for the save/cancel actions.
import { chromium, expect } from "@playwright/test";
import { readFile, mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
await mkdir("test-output", { recursive: true });
let browser;
for (let i = 0; i < 40; i++) {
  try {
    browser = await chromium.connectOverCDP("http://127.0.0.1:9223");
    break;
  } catch {
    await new Promise((r) => setTimeout(r, 500));
  }
}
if (!browser) throw Error("Native test WebView missing");
try {
  const page = browser
    .contexts()
    .flatMap((c) => c.pages())
    .find(
      (p) =>
        p.url().includes("tauri.localhost") || p.url().startsWith("tauri://"),
    );
  if (!page) throw Error("Native demo missing");
  await page.getByRole("gridcell").first().waitFor();
  await page.locator('[data-at="1,3"]').click();
  await page.getByLabel("画像サイズ").selectOption("640");
  const path = resolve(`test-output/native-dialog-${Date.now()}.png`);
  await writeFile(
    "test-output/native-image-dialog-target.json",
    JSON.stringify({ path }),
  );
  await page
    .getByRole("button", { name: "画像を端末に保存", exact: true })
    .click();
  console.log(`SAVE_DIALOG_READY ${path}`);
  await expect(
    page.getByText("盤面画像を保存しました", { exact: true }),
  ).toBeVisible({ timeout: 300000 });
  const bytes = await readFile(path);
  if (bytes.readUInt32BE(16) !== 640 || bytes.readUInt32BE(20) !== 640)
    throw Error("Saved PNG dimensions mismatch");
  await page
    .getByRole("button", { name: "画像を端末に保存", exact: true })
    .click();
  console.log("CANCEL_DIALOG_READY");
  await expect(
    page.getByText("保存をキャンセルしました", { exact: true }),
  ).toBeVisible({ timeout: 300000 });
  await page.screenshot({
    path: "test-output/native-image-dialog.png",
    fullPage: true,
  });
  console.log("Native save dialog, PNG file and cancel: passed.");
} finally {
  await browser.close();
}
