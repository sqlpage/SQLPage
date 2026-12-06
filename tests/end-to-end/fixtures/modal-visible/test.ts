import { expect, loadFragment, test } from "../../fixture.ts";

test("opens a modal once on load", async ({ page }) => {
  const modal = page.locator("#notice");
  await expect(modal).toBeVisible();
  await expect(page).toHaveURL(/\/modal-visible\/$/);
  await expect(modal.getByText("It works !")).toBeVisible();
  await expect(modal.locator(".modal-body")).toHaveAttribute(
    "class",
    "modal-body",
  );
  await expect(modal.locator(".modal-footer")).toHaveAttribute(
    "class",
    "modal-footer",
  );
  await expect(
    modal.locator(".modal-footer").getByRole("button", { name: "Close" }),
  ).toBeVisible();
  await expect(modal.locator("script")).toHaveCount(0);
  await expect(modal).not.toHaveAttribute("data-modal-visible");

  await page.keyboard.press("Escape");
  await expect(modal).toBeHidden();
  await page.evaluate(() => {
    document.dispatchEvent(new CustomEvent("fragment-loaded"));
  });
  await expect(modal).toBeHidden();
  await expect(page).toHaveURL(/\/modal-visible\/$/);
});

test("header close button dismisses a modal opened on load", async ({
  page,
}) => {
  const modal = page.locator("#notice");
  await expect(modal).toBeVisible();
  await modal.locator(".modal-header .btn-close").click();
  await expect(modal).toBeHidden();
});

test("stays closed until a hash link opens it", async ({ page }) => {
  for (const url of [
    "/modal-visible/?scenario=closed",
    "/modal-visible/?scenario=closed&visible=0",
  ]) {
    await page.goto(url);
    const modal = page.locator("#notice");
    await expect(modal).toBeHidden();
    await expect(modal).not.toHaveAttribute("data-modal-visible");
  }

  await page.goto("/modal-visible/?scenario=closed");
  await page.getByRole("link", { name: "Open notice" }).click();
  const modal = page.locator("#notice");
  await expect(modal).toBeVisible();
  await expect(page).toHaveURL(/#notice$/);
  await page.keyboard.press("Escape");
  await expect(modal).toBeHidden();
  await expect(page).toHaveURL(/#$/);
});

test("opens only the later visible modal", async ({ page }) => {
  await page.goto("/modal-visible/?scenario=two");
  await expect(page.locator("#second")).toBeVisible();
  await expect(page.locator("#first")).toBeHidden();
});

test("opens only the later visible modal in a loaded fragment", async ({
  page,
}) => {
  await page.goto("/modal-visible/?scenario=closed");
  await loadFragment(page, "/modal-visible/?scenario=two");

  const dialog = page.getByRole("dialog", { name: "Second" });
  await expect(dialog.getByText("Later")).toBeVisible();
  await expect(page.getByRole("dialog")).toHaveCount(1);
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toHaveCount(0);
});

test("keeps a hashed modal instead of the visible one", async ({ page }) => {
  await page.goto("/modal-visible/?scenario=hash-modal#other");
  await expect(page.locator("#other")).toBeVisible();
  await expect(page.locator("#notice")).toBeHidden();
});

test("opens the visible modal when the hash is not a modal", async ({
  page,
}) => {
  await page.goto("/modal-visible/?scenario=hash-anchor#section");
  await expect(page.locator("#notice")).toBeVisible();
  await expect(page).toHaveURL(/#section$/);
});
