import { expect, test } from "../../fixture.ts";

test("linked tracking blocks expose their title and open their details", async ({
  page,
}) => {
  const monday = page.getByRole("link", { name: "Monday: up" });
  await monday.hover();
  await expect(page.getByRole("tooltip")).toHaveText("Monday: up");
  await monday.click();
  await expect(page).toHaveURL(/\/tracking\/day\.sql\?day=Monday$/);
  await expect(page.getByText("Details for Monday")).toBeVisible();
});

test("tracking block with a link looks like one without", async ({ page }) => {
  const linked = await page
    .getByRole("link", { name: "Monday: up" })
    .boundingBox();
  const plain = await page
    .getByRole("img", { name: "Tuesday: down" })
    .boundingBox();
  expect(plain).toMatchObject({ width: linked?.width, height: linked?.height });
});
