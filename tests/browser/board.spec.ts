import { test, expect } from "@playwright/test";
test("two rendered boards keep independent WASM state", async ({ page }) => {
  await page.goto("/test.html");
  await expect(page.getByRole("gridcell")).toHaveCount(225);
  await page.evaluate(() => (window as any).probe.showSecond());
  await expect(page.getByRole("gridcell")).toHaveCount(450);
  await page.getByTestId("second-board").locator('[data-at="8,8"]').click();
  await expect(
    page.getByTestId("second-board").locator('[data-stone="128"]'),
  ).toHaveCount(1);
  await expect(
    page.getByTestId("first-board").locator('[data-stone="128"]'),
  ).toHaveCount(0);
  await expect(
    page.getByTestId("first-board").locator('[data-stone="63"]'),
  ).toHaveCount(1);
});
test("225 intersections × 8 orientations, all overlays and input inverse", async ({
  page,
}) => {
  await page.goto("/test.html");
  await expect(page.getByRole("gridcell")).toHaveCount(225);
  for (let o = 0; o < 8; o++) {
    await page.evaluate((o) => (window as any).probe.configure(o, "play"), o);
    await page.waitForTimeout(30);
    const result = await page.evaluate((o) => {
      const p = (window as any).probe,
        svg = document.querySelector("svg")!,
        matrix = svg.getScreenCTM()!;
      p.events = [];
      const errors: string[] = [];
      for (let i = 0; i < 225; i++) {
        const cell = svg.querySelector(
          `[data-at="${i % 15},${Math.floor(i / 15)}"] rect`,
        )!;
        const j = p.geometry.forward[o][i],
          x = 48 + (j % 15) * (544 / 14),
          y = 48 + Math.floor(j / 15) * (544 / 14);
        if (
          Math.abs(Number(cell.getAttribute("x")) + 544 / 28 - x) > 1e-7 ||
          Math.abs(Number(cell.getAttribute("y")) + 544 / 28 - y) > 1e-7
        )
          errors.push(`draw ${i}`);
        const v = new DOMPoint(x, y).matrixTransform(matrix);
        for (const name of ["pointerdown", "pointerup"])
          svg.dispatchEvent(
            new PointerEvent(name, {
              bubbles: true,
              pointerId: 1,
              button: 0,
              clientX: v.x,
              clientY: v.y,
            }),
          );
        if (
          JSON.stringify(p.events[i]?.at) !==
          JSON.stringify([i % 15, Math.floor(i / 15)])
        )
          errors.push(`input ${i}`);
      }
      const at = (i: number) => {
        const j = p.geometry.forward[o][i];
        return [
          48 + ((j % 15) * 544) / 14,
          48 + (Math.floor(j / 15) * 544) / 14,
        ];
      };
      const stone = svg.querySelector('[data-stone="63"]')!;
      if (Math.abs(Number(stone.getAttribute("cx")) - at(63)[0]) > 1e-7)
        errors.push("stone");
      const arrow = svg.querySelector("[data-arrow]")!;
      if (
        Math.abs(Number(arrow.getAttribute("x1")) - at(63)[0]) > 1e-7 ||
        Math.abs(Number(arrow.getAttribute("y2")) - at(159)[1]) > 1e-7
      )
        errors.push("arrow");
      const candidate = svg.querySelector("[data-candidate] circle")!;
      if (
        Math.abs(Number(candidate.getAttribute("cx")) - at(159)[0]) > 1e-7 ||
        Math.abs(Number(candidate.getAttribute("cy")) - at(159)[1]) > 1e-7
      )
        errors.push("candidate");
      const marker = svg.querySelector("[data-marker] rect")!;
      if (
        Math.abs(Number(marker.getAttribute("x")) + 13 - at(31)[0]) > 1e-7 ||
        Math.abs(Number(marker.getAttribute("y")) + 12 - at(31)[1]) > 1e-7
      )
        errors.push("marker");
      const forbidden = svg.querySelector("[data-forbidden] path")!;
      if (
        !forbidden
          .getAttribute("d")!
          .startsWith(`M${at(96)[0] - 6},${at(96)[1] - 6}`)
      )
        errors.push("forbidden");
      const last = svg.querySelector("[data-last-move]")!;
      if (Math.abs(Number(last.getAttribute("x")) + 5 - at(63)[0]) > 1e-7)
        errors.push("last");
      const number = svg.querySelector('[data-at="3,4"] text')!;
      if (
        number.textContent !== "1" ||
        Math.abs(Number(number.getAttribute("y")) - 5 - at(63)[1]) > 1e-7
      )
        errors.push("number");
      return { errors, count: p.events.length };
    }, o);
    expect(result).toEqual({ errors: [], count: 225 });
  }
});
test("readonly blocks mouse, right click, touch and keyboard; drag/cancel do not place", async ({
  page,
}) => {
  await page.goto("/test.html");
  await expect(page.getByRole("gridcell")).toHaveCount(225);
  await page.evaluate(() => (window as any).probe.configure(3, "readonly"));
  await page.waitForTimeout(30);
  await page.locator('[data-at="7,7"]').click();
  await page.locator("svg").click({ button: "right" });
  await page.locator('[data-at="7,7"]').focus();
  await page.keyboard.press("Enter");
  await page.keyboard.press("Space");
  await page.keyboard.press("Backspace");
  await page.evaluate(() => {
    const svg = document.querySelector("svg")!;
    for (const t of ["pointerdown", "pointerup"])
      svg.dispatchEvent(
        new PointerEvent(t, {
          bubbles: true,
          pointerId: 2,
          pointerType: "touch",
          clientX: 320,
          clientY: 320,
        }),
      );
  });
  expect(await page.evaluate(() => (window as any).probe.events)).toEqual([]);
  await page.evaluate(() => (window as any).probe.configure(0, "setup"));
  await page.waitForTimeout(30);
  await page.evaluate(() => {
    const svg = document.querySelector("svg")!;
    for (const [type, x] of [
      ["pointerdown", 100],
      ["pointermove", 130],
      ["pointerup", 130],
    ] as const)
      svg.dispatchEvent(
        new PointerEvent(type, {
          bubbles: true,
          pointerId: 1,
          clientX: x,
          clientY: 100,
        }),
      );
    for (const type of ["pointerdown", "pointercancel", "pointerup"])
      svg.dispatchEvent(
        new PointerEvent(type, {
          bubbles: true,
          pointerId: 2,
          clientX: 100,
          clientY: 100,
        }),
      );
  });
  expect(await page.evaluate(() => (window as any).probe.events)).toEqual([]);
  await page.locator('[data-at="7,7"]').focus();
  await page.keyboard.press("Enter");
  expect(await page.evaluate(() => (window as any).probe.events)).toEqual([
    { kind: "point", at: [7, 7] },
  ]);
});
