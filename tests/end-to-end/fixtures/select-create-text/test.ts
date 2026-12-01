import { expect, test } from "../../fixture.ts";

test("a keyboard user can create and submit a value from the translated option", async ({
  page,
}) => {
  await page.keyboard.press("Tab");
  await page.keyboard.type("Gruen");
  await expect(
    page.getByRole("option", { name: "Neu anlegen: Gruen…" }),
  ).toBeVisible();
  await page.keyboard.press("Enter");
  await page.getByRole("button", { name: "Save" }).press("Enter");
  await expect(page.getByText("Created: Gruen", { exact: true })).toBeVisible();
});

test("searchable selects keep their default copy and can translate empty results", async ({
  page,
}) => {
  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
  await page.keyboard.type("Gruen");
  await expect(page.getByRole("option", { name: "Add Gruen…" })).toBeVisible();
  await expect(page.getByText("No results found")).toBeVisible();
  await page.keyboard.press("Tab");
  await page.keyboard.type("Gruen");
  await expect(page.getByText("Keine Treffer")).toBeVisible();
});
