import { expect, test } from "../../fixture.ts";

for (const theme of ["light", "dark"]) {
  test(`colored values match their cards in the ${theme} theme`, async ({
    page,
  }) => {
    await page.goto(`/big-number/?theme=${theme}`);
    await expect(page.locator("body")).toHaveCSS("color-scheme", theme);

    const defaultColor = await page
      .getByText("9,012", { exact: true })
      .evaluate((value) => getComputedStyle(value).color);

    for (const { id, value } of [
      { id: "plain-color", value: page.getByText("1,234", { exact: true }) },
      { id: "linked-color", value: page.getByRole("link", { name: "5,678" }) },
    ]) {
      const item = page.locator(`#${id}`);
      const cardColor = await item
        .locator(".card")
        .evaluate((card) => getComputedStyle(card).color);

      // Matching two default-colored elements must not count as a color fix.
      expect(cardColor).not.toBe(defaultColor);
      await expect(value).toHaveCSS("color", cardColor);
    }
  });
}

test("long titles and descriptions wrap only when requested", async ({
  page,
}) => {
  await page.setViewportSize({ width: 640, height: 800 });
  for (const wrap of [false, true]) {
    await page.goto(`/big-number/?wrap=${wrap}`);
    const card = page.locator("#long-text .card");
    const title = card.getByText("Items checked across all locations", {
      exact: false,
    });
    const description = card.getByText(
      "Includes items from the main collection",
      {
        exact: false,
      },
    );
    for (const text of [title, description]) {
      const layout = await text.evaluate((element) => ({
        clipped: element.scrollWidth > element.clientWidth,
        multiline:
          element.clientHeight >
          1.5 * Number.parseFloat(getComputedStyle(element).lineHeight),
      }));
      expect(layout).toEqual({ clipped: !wrap, multiline: wrap });
    }
    if (wrap) {
      const neighbor = page.locator("#short-text .card");
      expect((await card.boundingBox())?.height).toBe(
        (await neighbor.boundingBox())?.height,
      );
    }
  }
});

test("title links have a usable target size", async ({ page }) => {
  const link = page.getByRole("link", { name: "Plain value" });
  const bounds = await link.boundingBox();
  expect(bounds?.width).toBeGreaterThanOrEqual(24);
  expect(bounds?.height).toBeGreaterThanOrEqual(24);
});
