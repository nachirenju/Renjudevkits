import { test, expect } from "@playwright/test";
test("all five pattern types, color legend, individual/all switches and live setup changes", async ({
  page,
}) => {
  await page.goto("/");
  await expect(page.getByRole("gridcell")).toHaveCount(225);
  await page
    .getByRole("button", { name: "連形の例を開く", exact: true })
    .click();
  for (const kind of ["five", "straightFour", "four", "openThree", "two"])
    await expect(
      page.locator(`[data-pattern="${kind}"]`).first(),
    ).toBeVisible(); // The colored capsule outline has nonzero visual bounds even on horizontal lines.
  const colors = await page
    .locator("[data-pattern-axis]")
    .evaluateAll((lines) => [
      ...new Set(lines.map((l) => l.getAttribute("stroke"))),
    ]);
  expect(colors).toHaveLength(5);
  await page.getByRole("checkbox", { name: "四を表示", exact: true }).uncheck();
  await expect(page.locator('[data-pattern="four"]')).toHaveCount(0);
  await expect(page.locator('[data-pattern="straightFour"]')).not.toHaveCount(
    0,
  );
  await page.getByRole("button", { name: "すべて非表示", exact: true }).click();
  await expect(page.locator("[data-pattern]")).toHaveCount(0);
  await page.getByRole("checkbox", { name: "活三を表示", exact: true }).check();
  await expect(page.locator('[data-pattern="openThree"]')).not.toHaveCount(0);
  await expect(page.locator('[data-pattern="five"]')).toHaveCount(0);
  await page.getByRole("button", { name: "すべて表示", exact: true }).click();
  await expect(page.locator('[data-pattern="five"]')).toHaveCount(1);
  await page.getByLabel("操作モード").selectOption("setup");
  await page.getByLabel("配置する石").selectOption("0");
  await page.locator('[data-at="3,1"]').click();
  await expect(page.locator('[data-pattern="five"]')).toHaveCount(0);
  await page.getByRole("button", { name: "← 戻る", exact: true }).click();
  await expect(page.locator('[data-pattern="five"]')).toHaveCount(1);
  await page.screenshot({
    path: "test-output/pattern-demo.png",
    fullPage: true,
  });
});
test("all pattern endpoints follow all eight core geometry transforms", async ({
  page,
}) => {
  await page.goto("/test.html");
  await expect(page.getByRole("gridcell")).toHaveCount(225);
  await page.evaluate(() => (window as any).probe.showPatterns());
  await expect(page.locator('[data-pattern="five"]')).toHaveCount(1);
  for (let orientation = 0; orientation < 8; orientation++) {
    await page.evaluate(
      (o) => (window as any).probe.configure(o, "readonly"),
      orientation,
    );
    await page.waitForTimeout(40);
    const failures = await page.evaluate((o) => {
      const p = (window as any).probe;
      const lines = [...document.querySelectorAll("[data-pattern-axis]")];
      const failures: string[] = [];
      p.patternReport.patterns.forEach((pattern: any, i: number) => {
        const points = [
          pattern.stones[0],
          pattern.stones[pattern.stones.length - 1],
        ];
        points.forEach(([x, y]: number[], end: number) => {
          const index = p.geometry.forward[o][y * 15 + x],
            expectedX = 48 + ((index % 15) * 544) / 14,
            expectedY = 48 + (Math.floor(index / 15) * 544) / 14;
          if (
            Math.abs(
              Number(lines[i].getAttribute(end ? "x2" : "x1")) - expectedX,
            ) > 1e-7 ||
            Math.abs(
              Number(lines[i].getAttribute(end ? "y2" : "y1")) - expectedY,
            ) > 1e-7
          )
            failures.push(`${i}:${end}`);
        });
      });
      return failures;
    }, orientation);
    expect(failures).toEqual([]);
  }
});
