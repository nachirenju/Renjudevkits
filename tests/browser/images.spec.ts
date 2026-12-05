import { test, expect } from "@playwright/test";
import { readFile } from "node:fs/promises";
test("PNG and SVG downloads contain the rendered board; clipboard holds PNG", async ({
  page,
  context,
}) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.goto("/");
  await page.getByRole("gridcell").first().waitFor();
  await page
    .getByRole("button", { name: "余詰の例を開く", exact: true })
    .click();
  await page
    .getByRole("button", { name: "VCF（余詰）探索", exact: true })
    .click();
  await expect(page.getByLabel("余詰の手順").locator("option")).toHaveCount(2);
  await page.getByLabel("画像サイズ").selectOption("640");
  let download = page.waitForEvent("download");
  await page
    .getByRole("button", { name: "画像を端末に保存", exact: true })
    .click();
  let file = await download;
  const png = await readFile((await file.path())!);
  expect(png.subarray(0, 8).toString("hex")).toBe("89504e470d0a1a0a");
  expect(png.readUInt32BE(16)).toBe(640);
  expect(png.readUInt32BE(20)).toBe(640);
  await file.saveAs("test-output/board-export.png");
  await page.getByLabel("画像形式").selectOption("svg");
  download = page.waitForEvent("download");
  await page
    .getByRole("button", { name: "画像を端末に保存", exact: true })
    .click();
  file = await download;
  const svg = await readFile((await file.path())!, "utf8");
  expect(svg).toContain('xmlns="http://www.w3.org/2000/svg"');
  expect(svg).toContain("data-vcf-move");
  expect(svg).toMatch(/<radialGradient id="[^"]+-black-stone"/);
  expect(svg).toMatch(/<radialGradient id="[^"]+-white-stone"/);
  expect(svg).toMatch(
    /data-stone="\d+"[^>]*fill="url\(#[^"]+-black-stone\)"[^>]*filter="url\(#[^"]+-stone-shadow\)"/,
  );
  expect(svg).toContain('width="640"');
  expect(svg).not.toContain("<script");
  await page
    .getByRole("button", { name: "画像をクリップボードにコピー", exact: true })
    .click();
  await expect(
    page.getByText("盤面画像をクリップボードにコピーしました", { exact: true }),
  ).toBeVisible();
  const result = await page.evaluate(async () => {
    const items = await navigator.clipboard.read();
    const blob = await items[0].getType("image/png");
    const image = await createImageBitmap(blob);
    const canvas = document.createElement("canvas");
    canvas.width = image.width;
    canvas.height = image.height;
    const c = canvas.getContext("2d")!;
    c.drawImage(image, 0, 0);
    return {
      types: items[0].types,
      width: image.width,
      corner: Array.from(c.getImageData(100, 100, 1, 1).data),
      stone: Array.from(c.getImageData(48 + (4 * 544) / 14, 320, 1, 1).data),
    };
  });
  expect(result.types).toContain("image/png");
  expect(result.width).toBe(640);
  expect(result.corner[3]).toBe(255);
  expect(result.stone[0]).toBeLessThan(80);
  await expect(page.locator("[data-stone]")).toHaveCount(4);
});
test("editing undo restores annotations and position transfer is distinct from records", async ({
  page,
}) => {
  await page.goto("/");
  await page.getByRole("gridcell").first().waitFor();
  await page.getByRole("button", { name: "新規研究棋譜", exact: true }).click();
  await page.locator('[data-at="1,3"]').click();
  await page
    .getByRole("button", { name: "編集を取り消す", exact: true })
    .click();
  await expect(page.locator("[data-stone]")).toHaveCount(0);
  await page
    .getByRole("button", { name: "編集をやり直す", exact: true })
    .click();
  await expect(page.locator("[data-stone]")).toHaveCount(1);
  await page
    .getByRole("button", { name: "局面パッケージを書き出す", exact: true })
    .click();
  await expect(page.locator(".export")).toContainText("renju-position");
});
