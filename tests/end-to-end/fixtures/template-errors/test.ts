import { expect, test } from "../../fixture.ts";

test("a template compile error shows its source and the opening SQL", async ({
  page,
}) => {
  await page.goto("/template-errors/compile.sql");
  const alert = page.getByRole("alert");
  const template = alert.locator("figure").filter({
    hasText: "diagnostic-compile.handlebars",
  });
  const sql = alert.locator("figure").filter({ hasText: "compile.sql" });

  await expect(template).toBeVisible();
  await expect(template.locator("figcaption")).toContainText(
    "Line 4, column 1",
  );
  await expect(sql.locator("figcaption")).toContainText("Line 2");
});

test("a template item error links to the SQL that produced the item", async ({
  page,
}) => {
  await page.goto("/template-errors/row.sql");
  const alert = page.getByRole("alert");
  const template = alert.locator("figure").filter({
    hasText: "diagnostic-row.handlebars",
  });
  const sql = alert.locator("figure").filter({ hasText: "row.sql" });

  await expect(template).toBeVisible();
  await expect(template.locator("figcaption")).toContainText(
    "Line 3, column 3",
  );
  await expect(sql.locator("figcaption")).toContainText("Line 3");
});

test("a template closing error keeps the SQL that opened it", async ({
  page,
}) => {
  await page.goto("/template-errors/close.sql");
  const alert = page.getByRole("alert");
  const template = alert.locator("figure").filter({
    hasText: "diagnostic-close.handlebars",
  });
  const sql = alert.locator("figure").filter({ hasText: "close.sql" });

  await expect(template).toBeVisible();
  await expect(template.locator("figcaption")).toContainText(
    "Line 5, column 3",
  );
  await expect(sql.locator("figcaption")).toContainText("Line 1");
});
