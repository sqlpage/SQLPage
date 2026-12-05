import { expect, test } from "../../fixture.ts";

test("pagination names its controls and only disables the requested links", async ({
  page,
}) => {
  for (const name of ["First page", "Next page", "Last page"]) {
    await expect(page.getByRole("link", { name })).toBeEnabled();
  }
  const first = page.getByRole("link", { name: "First page" });
  await expect(
    page.getByRole("link", { name: "Previous page" }),
  ).toBeDisabled();
  await first.focus();
  await page.keyboard.press("Tab");
  await expect(
    page.getByRole("link", { name: "1", exact: true }),
  ).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(page.getByRole("link", { name: "Next page" })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/#next$/);
});
