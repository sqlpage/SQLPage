import { expect, test } from "../../fixture.ts";

for (const [fixture, invalidCoordinates, hasMarker] of [
  ["valid-center", null, false],
  ["missing-center-longitude", "48.85,", false],
  ["invalid-center", "somewhere nice", false],
  ["valid-marker", null, true],
  ["invalid-and-valid-markers", "48.85,", true],
] as const) {
  test(`renders the map and reports invalid coordinates (${fixture})`, async ({
    page,
  }) => {
    const errors: string[] = [];
    page.on("console", (message) => {
      if (message.type() === "error") errors.push(message.text());
    });
    const response = await page.goto(`/map/${fixture}.sql`);
    expect(response?.ok()).toBe(true);
    await expect(page.getByRole("button", { name: "Zoom in" })).toBeVisible();
    await expect(page.getByRole("link", { name: "Leaflet" })).toHaveCSS(
      "text-decoration-line",
      "underline",
    );
    await expect(page.getByTitle("Paris")).toHaveCount(hasMarker ? 1 : 0);
    await expect(page.getByTitle("Half of Paris")).toHaveCount(0);

    await expect
      .poll(() => errors)
      .toEqual(
        invalidCoordinates ? [expect.stringContaining(invalidCoordinates)] : [],
      );
  });
}

test("GeoJSON features can set marker titles but not map credits", async ({
  page,
}) => {
  await page.goto("/map/geojson.sql");
  await expect(page.getByTitle("Paris")).toBeVisible();
  await expect(page.getByText("Feature credit")).toHaveCount(0);
});
