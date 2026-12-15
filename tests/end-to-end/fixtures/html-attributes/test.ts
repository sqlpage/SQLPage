import { expect, test } from "../../fixture.ts";

test("form controls receive escaped values and preserve built-in attributes", async ({
  page,
}) => {
  const form = page.locator("form#filters");
  await expect(form).toHaveAttribute("hx-get", "/search");
  const input = form.getByRole("textbox", { name: "query" });
  await expect(input).toHaveAttribute("data-hint", 'A & B " autofocus="yes');
  await expect(input).toHaveAttribute("data-count", "0");
  await expect(input).toHaveAttribute("readonly", "");
  for (const name of ["autofocus", "hidden", "title"]) {
    await expect(input).not.toHaveAttribute(name);
  }
  await expect(form.getByRole("combobox")).toHaveAttribute(
    "hx-trigger",
    "change",
  );
  await expect(form.getByRole("textbox", { name: "Memo" })).toBeVisible();
});

test("actions and items receive their own attributes", async ({ page }) => {
  const actions = page.locator('[aria-label="Actions"]');
  const edit = actions.getByRole("button", { name: "Edit" });
  await expect(edit).toHaveAttribute("hx-get", "/edit");
  await expect(edit).toHaveAttribute("href", "#edit");
  await expect(actions.getByRole("button", { name: "Save" })).toHaveAttribute(
    "data-action",
    "save",
  );
  await expect(
    page.locator('[data-grid="links"] [hx-target="this"]'),
  ).toContainText("Link");
  await expect(
    page.locator('[data-grid="cards"] [hx-trigger="load"]'),
  ).toContainText("News");
  const list = page.locator('[data-list="tasks"]');
  await expect(list.getByRole("link", { name: "Review" })).toHaveAttribute(
    "hx-get",
    "/review",
  );
  await expect(list.locator('[data-task="publish"]')).toContainText("Publish");
});

test("only the reserved table column sets row attributes", async ({ page }) => {
  const table = page.getByRole("table", { name: "Products" });
  await expect(table.getByRole("row", { name: /Tea/ })).toHaveAttribute(
    "data-key",
    "42",
  );
  await expect(table.getByRole("columnheader")).toHaveCount(2);
  await expect(
    table.getByRole("cell", { name: "ordinary cell" }),
  ).toBeVisible();
});
