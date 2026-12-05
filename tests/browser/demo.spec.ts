import { test, expect } from "@playwright/test";
import { resolve } from "node:path";
test("demo actual WASM: moves, setup, file roundtrip, branch, comments and ExportLoss", async ({
  page,
}) => {
  await page.goto("/");
  await expect(page.getByRole("gridcell")).toHaveCount(225);
  await page.locator('[data-at="7,7"]').click();
  await expect(page.locator("[data-stone]")).toHaveCount(1);
  await expect(page.locator("[data-last-move]")).toHaveCount(1);
  await page.getByRole("button", { name: "← 戻る", exact: true }).click();
  await expect(page.locator("[data-stone]")).toHaveCount(0);
  await page.getByRole("button", { name: "進む →", exact: true }).click();
  await expect(page.locator("[data-stone]")).toHaveCount(1);
  await page.getByLabel("操作モード").selectOption("setup");
  await page.getByLabel("配置する石").selectOption("2");
  await page.locator('[data-at="5,5"]').click();
  await expect(page.locator("[data-stone]")).toHaveCount(2);
  await page.getByLabel("配置する石").selectOption("0");
  await page.locator('[data-at="5,5"]').click();
  await expect(page.locator("[data-stone]")).toHaveCount(1);
  await page.getByRole("button", { name: "研究例を開く", exact: true }).click();
  await expect(page.locator("[data-candidate]")).toHaveCount(1);
  await expect(page.locator("[data-arrow]")).toHaveCount(1);
  await page.locator('[data-node="1"]').click();
  await expect(page.locator("[data-stone]")).toHaveCount(1);
  await page.locator('[data-node="3"]').click();
  await expect(page.locator("[data-stone]")).toHaveCount(2);
  await page.getByLabel("コメント", { exact: true }).fill("browser regression");
  await page.getByRole("button", { name: "コメント保存", exact: true }).click();
  await page.getByRole("button", { name: "主変化にする", exact: true }).click();
  await page.getByRole("button", { name: "標準SGF保存", exact: true }).click();
  await expect(page.getByTestId("export-losses").locator("li")).not.toHaveCount(
    0,
  );
  await expect(page.getByLabel("保存内容の確認")).toContainText(
    "保持されません",
  );
  await page.getByRole("button", { name: "閉じる", exact: true }).click();
  await page
    .getByRole("button", { name: "SDK拡張SGF保存", exact: true })
    .click();
  const downloadPromise = page.waitForEvent("download");
  await page
    .getByRole("button", { name: "確認してダウンロード", exact: true })
    .click();
  const download = await downloadPromise;
  const file = await download.path();
  expect(file).toBeTruthy();
  await page.getByRole("button", { name: "新規対局", exact: true }).click();
  await page.getByLabel("棋譜ファイル", { exact: true }).setInputFiles({
    name: "roundtrip.sgf",
    mimeType: "text/plain",
    buffer: await import("node:fs/promises").then((fs) => fs.readFile(file!)),
  });
  await expect(page.locator("[data-candidate]")).toHaveCount(1);
  await page.locator('[data-node="3"]').click();
  await expect(page.getByLabel("コメント", { exact: true })).toHaveValue(
    "browser regression",
  );
  await page
    .getByLabel("棋譜ファイル", { exact: true })
    .setInputFiles(resolve("examples/basic-viewer/public/demo.json"));
  await expect(page.locator("[data-candidate]")).toHaveCount(1);
  await page.getByLabel("棋譜ファイル", { exact: true }).setInputFiles({
    name: "bad.json",
    mimeType: "application/json",
    buffer: Buffer.from("{bad"),
  });
  await expect(page.getByRole("alert")).toBeVisible();
  await expect(page.locator("[data-candidate]")).toHaveCount(1);
});
test("forbidden, research diagnosis and StrictGame rejection are visible", async ({
  page,
}) => {
  await page.goto("/");
  await expect(page.getByRole("gridcell")).toHaveCount(225);
  const sgf = "(;GM[4]SZ[15]AB[fg][hg][gf][gh];B[gg]C[研究])";
  await page.getByLabel("棋譜ファイル", { exact: true }).setInputFiles({
    name: "research.sgf",
    mimeType: "text/plain",
    buffer: Buffer.from(sgf),
  });
  await expect(page.locator('[data-forbidden="6,6"]')).toHaveCount(1);
  await page.locator('[data-at="6,6"]').click();
  await expect(page.getByRole("alert")).toBeVisible();
  await page.locator('[data-node="1"]').click();
  await expect(page.locator(".diagnostics")).toBeVisible();
  await page
    .getByRole("button", { name: "StrictGame検証", exact: true })
    .click();
  await expect(page.getByRole("alert")).toBeVisible();
  await page
    .getByRole("button", { name: "Structural再生", exact: true })
    .click();
  await expect(page.locator("[data-stone]")).toHaveCount(5);
});
test("touch input, responsive board and game win display", async ({
  browser,
}) => {
  const context = await browser.newContext({
    hasTouch: true,
    viewport: { width: 390, height: 844 },
  });
  const page = await context.newPage();
  await page.goto("http://127.0.0.1:1420/");
  await expect(page.getByRole("gridcell")).toHaveCount(225);
  for (const at of [
    [0, 0],
    [0, 1],
    [1, 0],
    [1, 1],
    [2, 0],
    [2, 1],
    [3, 0],
    [3, 1],
    [4, 0],
  ]) {
    await page.locator(`[data-at="${at}"]`).tap();
    await expect(page.locator("[data-stone]")).toHaveCount(
      at[0] * 2 + (at[1] === 0 ? 1 : 2),
    );
  }
  await expect(page.getByTestId("status")).toHaveText("黒の勝ち");
  const box = await page.locator("svg").boundingBox();
  expect(box!.width).toBeLessThanOrEqual(390);
  await page.getByLabel("操作モード").selectOption("readonly");
  await page.locator('[data-at="8,8"]').tap();
  await expect(page.locator("[data-stone]")).toHaveCount(9);
  await context.close();
});
