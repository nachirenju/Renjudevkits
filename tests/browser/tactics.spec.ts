import { test, expect } from "@playwright/test";
test("normal VCF and extra variations are separate, preview never alters stones", async ({
  page,
}) => {
  await page.goto("/");
  await page.getByRole("gridcell").first().waitFor();
  await page
    .getByRole("button", { name: "余詰の例を開く", exact: true })
    .click();
  await expect(page.locator("[data-stone]")).toHaveCount(4);
  await page.getByRole("button", { name: "通常VCF探索", exact: true }).click();
  await expect(page.getByTestId("analysis-status")).toHaveText("発見");
  await expect(page.locator("[data-vcf-move]")).toHaveCount(1);
  for (let o = 0; o < 8; o++) {
    await page.getByLabel("向き", { exact: true }).selectOption(String(o));
    const error = await page.evaluate(() => {
      const group = document.querySelector("[data-vcf-move]")!;
      const at = group.getAttribute("data-vcf-move");
      const c = group.querySelector("circle")!;
      const r = document.querySelector(`[data-at="${at}"] rect`)!;
      return (
        Math.abs(
          +c.getAttribute("cx")! -
            (+r.getAttribute("x")! + +r.getAttribute("width")! / 2),
        ) +
        Math.abs(
          +c.getAttribute("cy")! -
            (+r.getAttribute("y")! + +r.getAttribute("height")! / 2),
        )
      );
    });
    expect(error).toBeLessThan(0.001);
  }
  await expect(page.getByLabel("余詰の手順")).toHaveCount(0);
  await page
    .getByRole("button", { name: "VCF（余詰）探索", exact: true })
    .click();
  await expect(page.getByLabel("余詰の手順").locator("option")).toHaveCount(2);
  const first = await page
    .locator("[data-vcf-move]")
    .getAttribute("data-vcf-move");
  await page.getByLabel("余詰の手順").selectOption("1");
  await expect(page.locator("[data-vcf-move]")).not.toHaveAttribute(
    "data-vcf-move",
    first!,
  );
  await page.getByLabel("VCF手順表示").fill("0");
  await expect(page.locator("[data-vcf-move]")).toHaveCount(0);
  await expect(page.locator("[data-stone]")).toHaveCount(4);
  await page.getByLabel("余詰上限").fill("1");
  await page
    .getByRole("button", { name: "VCF（余詰）探索", exact: true })
    .click();
  await expect(page.getByTestId("analysis-status")).toContainText("一部の結果");
  await expect(page.getByLabel("余詰の手順").locator("option")).toHaveCount(1);
  await page.getByLabel("操作モード").selectOption("setup");
  await page.locator('[data-at="0,0"]').click();
  await expect(page.locator("[data-vcf-move]")).toHaveCount(0);
});
test("Threat markers, worker cancellation and live edits", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("gridcell").first().waitFor();
  await page
    .getByRole("button", { name: "Threatの例を開く", exact: true })
    .click();
  await page.getByLabel("探索時間").fill("3000");
  await page.getByRole("button", { name: "Threat検出", exact: true }).click();
  await expect(page.locator('[data-threat="6,7"]')).toBeVisible({
    timeout: 15000,
  });
  for (let o = 0; o < 8; o++) {
    await page.getByLabel("向き", { exact: true }).selectOption(String(o));
    const error = await page.evaluate(() => {
      const c = document.querySelector('[data-threat="6,7"] circle')!,
        r = document.querySelector('[data-at="6,7"] rect')!;
      return (
        Math.abs(
          +c.getAttribute("cx")! -
            (+r.getAttribute("x")! + +r.getAttribute("width")! / 2),
        ) +
        Math.abs(
          +c.getAttribute("cy")! -
            (+r.getAttribute("y")! + +r.getAttribute("height")! / 2),
        )
      );
    });
    expect(error).toBeLessThan(0.001);
  }
  await page
    .getByRole("button", { name: "探索表示を消す", exact: true })
    .click();
  await expect(page.locator("[data-threat]")).toHaveCount(0);
  await page.getByRole("button", { name: "Threat検出", exact: true }).click();
  await page.getByRole("button", { name: "探索を中止", exact: true }).click();
  await expect(page.getByTestId("analysis-status")).toHaveText("中止");
  await expect(page.locator("[data-threat]")).toHaveCount(0);
  await page.getByRole("button", { name: "Threat検出", exact: true }).click();
  await page.getByLabel("操作モード").selectOption("setup");
  await page.locator('[data-at="0,0"]').click();
  await expect(page.locator("[data-stone]")).toHaveCount(6);
  await expect(
    page.getByRole("button", { name: "Threat検出", exact: true }),
  ).toBeEnabled();
  await expect(page.locator("[data-threat]")).toHaveCount(0);
  await page.screenshot({
    path: "test-output/tactics-demo.png",
    fullPage: true,
  });
});
