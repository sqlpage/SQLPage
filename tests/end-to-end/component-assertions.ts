import { expect, type Page } from "@playwright/test";

export async function checkToastNotifications(page: Page) {
  const automatic = page.locator("#toast-auto");
  await automatic.getByRole("button", { name: "Close notification" }).click();
  await expect(automatic).toBeHidden();
  await expect(page.locator("main")).toBeFocused();

  const stackOne = page.locator("#toast-stack-one");
  const stackTwo = page.locator("#toast-stack-two");
  await expect(stackOne).toBeHidden();
  await page.getByRole("button", { name: "Show queued notifications" }).click();
  await expect(stackOne).toBeVisible();
  await expect(stackTwo).toBeVisible();
  expect(decodeURIComponent(new URL(page.url()).hash)).toBe(
    "#queued notifications",
  );
  const [firstBox, secondBox] = await Promise.all([
    stackOne.boundingBox(),
    stackTwo.boundingBox(),
  ]);
  if (!firstBox || !secondBox) throw new Error("Missing queued notifications");
  expect(secondBox.y).toBeGreaterThanOrEqual(firstBox.y + firstBox.height);
  expect(secondBox.x + secondBox.width).toBeCloseTo(
    firstBox.x + firstBox.width,
  );

  const temporary = page.locator("#toast-short");
  await expect(temporary).toBeVisible();
  await expect(temporary).toBeHidden({ timeout: 5000 });
  await expect(stackOne).toBeVisible();
  await page.evaluate(() =>
    document.dispatchEvent(new CustomEvent("fragment-loaded")),
  );
  await expect(temporary).toBeHidden();
  await expect(automatic).toBeHidden();

  const dismissible = page.locator("#toast-dismissible");
  await page.getByRole("button", { name: "Show dismissible error" }).click();
  const closeButton = dismissible.getByRole("button", {
    name: "Close notification",
  });
  await expect(closeButton).toBeVisible();
  await expect(closeButton).toHaveCSS(
    "background-color",
    await dismissible.evaluate((toast) => getComputedStyle(toast).color),
  );
  await page.evaluate(() => {
    window.history.replaceState({ toastTest: true }, "", window.location.href);
  });
  await dismissible.getByRole("button", { name: "Close notification" }).click();
  await expect(dismissible).toBeHidden();
  expect(await page.evaluate(() => window.history.state)).toEqual({
    toastTest: true,
  });
  await page.getByRole("button", { name: "Show dismissible error" }).click();
  await expect(dismissible).toBeVisible();
  await dismissible.getByRole("button", { name: "Close notification" }).click();
  await page
    .getByRole("button", { name: "Show non-dismissible status" })
    .click();
  await expect(
    page.locator("#toast-nondismissible").getByRole("button"),
  ).toHaveCount(0);

  await page.getByRole("button", { name: "Show rich notifications" }).click();
  await expect(page.locator("#toast-markdown strong")).toHaveText("2.0");
  await expect(page.locator("#toast-markdown a")).toHaveAttribute(
    "href",
    "https://example.com/releases",
  );
  const linkStyle = await page.locator("#toast-markdown a").evaluate((link) => {
    if (!link.parentElement) throw new Error("Missing toast link parent");
    const style = getComputedStyle(link);
    return {
      color: style.color,
      parentColor: getComputedStyle(link.parentElement).color,
      textDecorationLine: style.textDecorationLine,
    };
  });
  expect(linkStyle.color).toBe(linkStyle.parentColor);
  expect(linkStyle.textDecorationLine).toBe("underline");
  await expect(page.locator("#toast-plain strong")).toHaveCount(0);
  await expect(page.locator("#toast-plain")).toContainText(
    "<strong>Plain text stays escaped</strong>",
  );
  await page.getByRole("button", { name: "Show bottom notification" }).click();
  const bottom = page.locator("#toast-bottom-center");
  await expect(bottom).toBeVisible();
  const box = await bottom.boundingBox();
  const viewport = page.viewportSize();
  if (!box || !viewport) throw new Error("Missing bottom notification");
  expect(box.x + box.width / 2).toBeCloseTo(viewport.width / 2);
  expect(box.y).toBeGreaterThan(viewport.height / 2);
}

export async function checkTableFiltering(page: Page, fragment = false) {
  const tableSection = page.locator(".card", {
    has: page.getByRole("cell", { name: "Chart", exact: true }),
  });

  if (fragment) {
    await tableSection
      .locator(".card-body")
      .dispatchEvent("fragment-loaded", { bubbles: true });
    const otherTable = page.getByRole("table").filter({
      has: page.getByRole("button", { name: "id", exact: true }),
    });
    await otherTable.getByRole("button", { name: "id", exact: true }).click();
    await expect(otherTable.getByRole("cell").first()).toHaveText("31456");
  }
  const searchInput = tableSection.getByPlaceholder("Search…");
  await searchInput.fill("chart");
  const chartCell = tableSection.getByRole("cell", { name: "Chart" });
  await expect(chartCell).toBeVisible();
  await expect(chartCell).toHaveCSS("vertical-align", "middle");
  await expect(
    tableSection.getByRole("cell", { name: "Table" }),
  ).not.toBeVisible();
}

export async function checkTableSort(
  page: Page,
  column: string,
  reverse = false,
) {
  const table = page.getByRole("table").filter({
    has: page.getByRole("cell", { name: "31456" }),
  });
  const sort = table.getByRole("button", { name: column, exact: true });
  const columns = await table.getByRole("columnheader").allTextContents();
  const index = columns.findIndex((name) => name.trim() === column);
  expect(index).toBeGreaterThanOrEqual(0);
  await sort.click();
  if (reverse) await sort.click();
  const rows = await table
    .getByRole("row")
    .filter({ has: page.getByRole("cell") })
    .all();
  const values = await Promise.all(
    rows.map(async (row) =>
      Number.parseInt(
        (
          (await row.getByRole("cell").nth(index).textContent()) ?? ""
        ).replaceAll(",", ""),
        10,
      ),
    ),
  );
  expect(values.length).toBeGreaterThan(1);
  expect(values.every(Number.isFinite)).toBe(true);
  expect(values).toEqual(
    [...values].sort(reverse ? (a, b) => b - a : (a, b) => a - b),
  );
}

export async function checkModal(page: Page) {
  const openButton = page.getByRole("button", { name: "Open a simple modal" });
  await openButton.click();

  const modal = page.getByRole("dialog", { name: "A modal box" });
  await expect(modal).toBeVisible();

  await page.keyboard.press("Escape");
  await expect(modal).not.toBeVisible();

  await openButton.click();
  await expect(modal).toBeVisible();
  await modal.getByRole("button", { name: "Close" }).first().click();
  await expect(modal).not.toBeVisible();
}
