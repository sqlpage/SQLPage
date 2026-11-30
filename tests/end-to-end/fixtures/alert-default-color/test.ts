import { expect, test } from "../../fixture.ts";

test("an alert without color uses the info color", async ({ page }) => {
  await expect(page.locator(".alert").first()).toHaveClass(/\balert-info\b/);
});

test("the role attribute of every alert is exactly alert", async ({ page }) => {
  await expect(page.locator('.alert[role="alert"]')).toHaveCount(2);
});
