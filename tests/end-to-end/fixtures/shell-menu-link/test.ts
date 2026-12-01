import { expect, test } from "../../fixture.ts";

test("a JSON menu item with a link is announced as a link", async ({
  page,
}) => {
  await expect(page.getByRole("link", { name: "Reports" })).toHaveAttribute(
    "href",
    "reports.sql",
  );
  await expect(page.getByRole("button", { name: "Reports" })).toHaveCount(0);
});

test("a JSON menu item with a submenu stays a button", async ({ page }) => {
  const settings = page.getByRole("link", { name: "Settings" });
  await expect(settings).toBeHidden();
  await page.getByRole("button", { name: "More" }).click();
  await expect(settings).toBeVisible();
});

test("a plain string menu item is still a link", async ({ page }) => {
  await expect(page.getByRole("link", { name: "about" })).toHaveAttribute(
    "href",
    "about.sql",
  );
});
