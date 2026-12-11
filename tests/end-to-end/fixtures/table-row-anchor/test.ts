import { expect, type Page, test } from "../../fixture.ts";

async function expectRowBelowHeader(page: Page) {
  const header = page.getByRole("columnheader", { name: "Jump to row" });
  const target = page.getByRole("row", { name: "Row 8", exact: true });

  // Playwright's visibility checks don't detect overlap. Allow a pixel for
  // scroll rounding when comparing the target to the sticky header.
  await expect
    .poll(async () => {
      const heading = await header.boundingBox();
      const row = await target.boundingBox();
      if (!heading || !row) return Number.NEGATIVE_INFINITY;
      return row.y - (heading.y + heading.height);
    })
    .toBeGreaterThanOrEqual(-1);
  await expect(target).toBeInViewport();
}

for (const narrow of [false, true]) {
  const header = narrow ? "resized" : "default";
  test(`a row link clears the ${header} frozen table header`, async ({
    page,
  }) => {
    if (narrow) await page.setViewportSize({ width: 800, height: 720 });
    await page.getByRole("link", { name: "Row 8", exact: true }).click();
    await expect(page).toHaveURL(/#row-8$/);
    await expectRowBelowHeader(page);
  });
}

test("a direct row URL clears a tall frozen table header", async ({ page }) => {
  await page.setViewportSize({ width: 800, height: 720 });
  await page.goto("/table-row-anchor/?direct=1#row-8");
  await expectRowBelowHeader(page);
});
