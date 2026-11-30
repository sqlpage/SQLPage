import { expect, type Page, test } from "../../fixture.ts";

async function search(page: Page, name: string, text: string) {
  const field = page
    .locator("label")
    .filter({ has: page.locator(`select[name="${name}"]`) });
  const input = field.locator('input[role="combobox"]');
  await field.locator(".ts-control").click();
  await input.fill(text);
  return { input, dropdown: field.getByRole("listbox") };
}

test("translated texts, and the create row is the active option", async ({
  page,
}) => {
  const { input, dropdown } = await search(page, "translated", "Gruen");
  const create = dropdown.getByRole("option", { name: "Neu anlegen: Gruen…" });
  await expect(create).toBeVisible();
  await expect(input).toHaveAttribute(
    "aria-activedescendant",
    (await create.getAttribute("id")) ?? "",
  );
  await expect(dropdown.getByText("Keine Treffer")).toBeVisible();
});

test("without the properties, the texts stay the same", async ({ page }) => {
  const { dropdown } = await search(page, "default", "Gruen");
  await expect(
    dropdown.getByRole("option", { name: "Add Gruen…" }),
  ).toBeVisible();
  await expect(dropdown.getByText("No results found")).toBeVisible();
});
