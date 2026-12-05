import { expect, test } from "../../fixture.ts";

test("fragment dropdown opens and closes once per click after repeated events", async ({
  page,
}) => {
  await page
    .locator("main")
    .dispatchEvent("fragment-loaded", { bubbles: true });
  await page.evaluate(() =>
    document.dispatchEvent(new CustomEvent("fragment-loaded")),
  );
  const toggle = page.getByRole("button", { name: "Constitution" });
  const choice = page.getByRole("link", { name: "One", exact: true });
  await toggle.click();
  await expect(choice).toBeVisible();
  await toggle.click();
  await expect(choice).toBeHidden();
});
