import { expect, loadFragment, test } from "../../fixture.ts";

test("tokenizer failures show the original position and copy the report", async ({
  page,
  context,
}) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  const response = await page.goto(
    "/error-report/tokenizer.sql?customer=example",
  );
  expect(response?.status()).toBe(500);
  const alert = page.getByRole("alert");
  await expect(
    alert.getByRole("heading", { name: "Unterminated string literal" }),
  ).toBeVisible();
  await expect(alert.getByText("Line 5, column 14")).toBeVisible();
  await expect(alert.locator("mark")).toHaveText("'");
  await alert.getByRole("button", { name: "Copy report" }).click();
  await expect(alert.getByRole("button", { name: "Copied" })).toBeVisible();
  const report = await page.evaluate(() => navigator.clipboard.readText());
  expect(report).toContain("SELECT café, 'unfinished");
  expect(report).toContain("GET /error-report/tokenizer.sql?customer=example");
  await expect(alert.getByRole("textbox")).toHaveCount(0);
});

test("source line numbers stay whole when source text wraps", async ({
  page,
}) => {
  const response = await page.goto("/error-report/line-numbers.sql");
  expect(response?.status()).toBe(500);
  const source = page.getByRole("alert").locator("figure");
  await expect(source.locator("figcaption")).toContainText(
    "Statement starts on line 11",
  );
  const numbers = source.getByText(/^\d+$/);

  for (const width of [1200, 320]) {
    await page.setViewportSize({ width, height: 800 });
    await expect(numbers).toHaveText(["9", "10", "11", "12"]);
    const numberFragments = await numbers.evaluateAll((elements) =>
      elements.map((element) => {
        const range = document.createRange();
        range.selectNodeContents(element);
        return range.getClientRects().length;
      }),
    );
    expect(numberFragments).toEqual([1, 1, 1, 1]);
  }
  await expect(source.locator("pre").nth(1)).toHaveText("");
  expect(
    await source
      .locator("pre")
      .first()
      .evaluate((element) => {
        const lineHeight = Number.parseFloat(
          getComputedStyle(element).lineHeight,
        );
        return element.getBoundingClientRect().height > lineHeight;
      }),
  ).toBe(true);
  const clipped = await source.evaluate((figure) => {
    const rightEdge = figure.getBoundingClientRect().right;
    return Array.from(figure.querySelectorAll("pre")).some((line) => {
      const range = document.createRange();
      range.selectNodeContents(line);
      return Array.from(range.getClientRects()).some(
        (box) => box.right > rightEdge,
      );
    });
  });
  expect(clipped).toBe(false);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(
    320,
  );
});

test("late redirects keep preceding content and disclose the request", async ({
  page,
}) => {
  const response = await page.goto("/error-report/late.sql?view=compact");
  expect(response?.status()).toBe(200);
  await expect(page.getByText("Settings", { exact: true })).toBeVisible();
  const alert = page.getByRole("alert");
  await expect(
    alert.getByRole("heading", {
      name: "The redirect component came after page content",
    }),
  ).toBeVisible();
  await expect(alert.locator("figcaption")).toContainText("Line 2");
  await expect(alert.locator("figure")).toContainText(
    "'redirect' AS component",
  );
  await alert.getByRole("button", { name: "Request and runtime" }).click();
  await expect(
    alert.getByText("GET /error-report/late.sql?view=compact", { exact: true }),
  ).toBeVisible();
  await expect(alert.getByText("user-agent", { exact: true })).toHaveCount(0);
  await expect(
    alert.getByRole("button", { name: "Request headers" }),
  ).toHaveCount(0);
  await page.setViewportSize({ width: 320, height: 800 });
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(
    320,
  );
});

test("database errors keep authored locations separate from driver positions", async ({
  page,
}) => {
  const database = process.env.FIXTURES_DATABASE_URL ?? "sqlite:";
  test.skip(
    !/^(sqlite|postgres|postgresql):/.test(database),
    "This fixture checks SQLite and PostgreSQL error reports",
  );
  await page.goto("/error-report/driver-position.sql");
  const alert = page.getByRole("alert");
  const authored = alert
    .locator("figure")
    .filter({ hasText: "driver-position.sql" });
  await expect(authored.getByText("Lines 3–4")).toBeVisible();
  await expect(authored).toContainText("diagnostic_missing_column");
  await alert.getByRole("button", { name: "SQL, request and runtime" }).click();
  if (database.startsWith("sqlite:")) {
    // SQLx 0.9.1 supplies the error message without a SQLite cursor.
    await expect(
      alert.getByText("SQL sent to database", { exact: true }),
    ).toBeVisible();
    await expect(
      alert.getByText(/^SELECT 'é', diagnostic_missing_column FROM/),
    ).toBeVisible();
    return;
  }
  const sent = alert
    .locator("figure")
    .filter({ hasText: "SQL sent to database" });
  await expect(sent.getByText("Line 1, column 13")).toBeVisible();
  await expect(sent.locator("mark")).toHaveText("d");
});

test("database errors distinguish authored SQL from the statement sent", async ({
  page,
}) => {
  await page.goto("/error-report/database.sql");
  const alert = page.getByRole("alert");
  await expect(alert.getByText("Lines 4–5")).toBeVisible();
  await expect(alert.locator("figure")).toContainText(
    "sqlpage_missing_report_table",
  );
  await alert.getByRole("button", { name: "SQL, request and runtime" }).click();
  await expect(
    alert.getByText("SQL sent to database", { exact: true }),
  ).toBeVisible();
});

test("unknown functions show their name and location, including in an included file", async ({
  page,
}) => {
  for (const file of ["unknown", "include"]) {
    const response = await page.goto(`/error-report/${file}.sql`);
    expect(response?.status()).toBe(500);
    const alert = page.getByRole("alert");
    await expect(
      alert.getByRole("heading", {
        name: "Unknown SQLPage function sqlpage.no_such_function",
        exact: true,
      }),
    ).toBeVisible();
    await expect(
      alert.getByRole("link", { name: "SQLPage function reference" }),
    ).toBeVisible();
    await expect(alert.getByText("Line 3, column 13")).toBeVisible();
    await expect(alert.locator("mark")).toHaveText("no_such_function");
    await expect(alert.locator("figcaption")).toContainText("unknown.sql");
    await expect(alert.locator("figure")).toContainText(
      "sqlpage.no_such_function()",
    );
  }
});

test("a computed column error highlights the failing call and keeps the native detail", async ({
  page,
}) => {
  await page.goto("/error-report/computed.sql");
  await expect(
    page.getByText("Before the error", { exact: true }),
  ).toBeVisible();
  const alert = page.getByRole("alert");
  await expect(
    alert.getByRole("heading", {
      name: "Could not compile regular expression",
    }),
  ).toBeVisible();
  await expect(alert.getByText("Line 5, column 13")).toBeVisible();
  await expect(alert.locator("mark")).toHaveText("regex_match");
  await expect(alert.locator("figure")).toContainText(
    "sqlpage.regex_match(pattern, 'test')",
  );
  await alert.getByRole("button", { name: "Technical details" }).click();
  await expect(alert.getByText(/unclosed character class/)).toBeVisible();
});

test("a failed function argument highlights the inner call before binding", async ({
  page,
}) => {
  const response = await page.goto("/error-report/function-binding.sql");
  expect(response?.status()).toBe(500);
  const alert = page.getByRole("alert");
  await expect(
    alert.getByRole("heading", {
      name: 'Unable to parse "nope" as a positive integer',
    }),
  ).toBeVisible();
  await expect(alert.getByText("Line 3, column 17")).toBeVisible();
  await expect(alert.locator("mark")).toHaveText("random_string");
});

test("run_sql preserves the failing function's location in the child file", async ({
  page,
}) => {
  const response = await page.goto("/error-report/function-include.sql");
  expect(response?.status()).toBe(500);
  const alert = page.getByRole("alert");
  await expect(
    alert.getByRole("heading", {
      name: "Could not compile regular expression",
    }),
  ).toBeVisible();
  await expect(alert.locator("figcaption")).toContainText("computed.sql");
  await expect(alert.getByText("Line 5, column 13")).toBeVisible();
  await expect(alert.locator("mark")).toHaveText("regex_match");
});

test("a denied clipboard leaves the report in place", async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, "clipboard", { value: undefined });
    document.execCommand = () => false;
  });
  await page.goto("/error-report/late.sql");
  const alert = page.getByRole("alert");
  await alert.getByRole("button", { name: "Copy report" }).click();
  await expect(
    alert.getByRole("button", { name: "Copy failed" }),
  ).toBeVisible();
  const saved = page.waitForEvent("download");
  await alert.getByRole("link", { name: "Save report" }).click();
  expect((await saved).suggestedFilename()).toBe("sqlpage-error.txt");
  await expect(alert.getByRole("textbox")).toHaveCount(0);
  await expect(
    alert.getByRole("button", { name: "Request and runtime" }),
  ).toHaveAttribute("aria-expanded", "false");
});

test("selection fallback copies from a component that handles its own click", async ({
  page,
}) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, "clipboard", { value: undefined });
  });
  await page.goto("/error-report/tokenizer.sql?filter=sample");
  const button = page.getByRole("button", { name: "Copy report" });
  await button.evaluate((element) => {
    element.addEventListener("click", (event) => event.stopPropagation());
  });
  await button.click();
  await expect(page.getByRole("button", { name: "Copied" })).toBeFocused();
  // Paste into an independent editor to check what the browser actually copied.
  await page.evaluate(() => {
    const editor = document.createElement("textarea");
    document.body.append(editor);
    editor.focus();
  });
  await page.keyboard.press("ControlOrMeta+v");
  await expect(page.getByRole("textbox")).toHaveValue(
    /GET \/error-report\/tokenizer.sql\?filter=sample/,
  );
});

test("the error card copies even when the shell script is unavailable", async ({
  page,
  context,
}) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.route(/\/sqlpage\.[a-f0-9]+\.js$/, (route) => route.abort());
  await page.goto("/error-report/tokenizer.sql?client=standalone");
  const alert = page.getByRole("alert");
  await alert.getByRole("button", { name: "Copy report" }).click();
  await expect(alert.getByRole("button", { name: "Copied" })).toBeVisible();
  expect(await page.evaluate(() => navigator.clipboard.readText())).toContain(
    "client=standalone",
  );
});

test("a page with scripts blocked can save the plain-text report", async ({
  page,
}) => {
  await page.route(/\.js$/, (route) => route.abort());
  await page.goto("/error-report/tokenizer.sql?client=nojs");
  const alert = page.getByRole("alert");
  await expect(alert.getByRole("button", { name: "Copy report" })).toHaveCount(
    0,
  );
  const saved = page.waitForEvent("download");
  await alert.getByRole("link", { name: "Save report" }).click();
  const stream = await (await saved).createReadStream();
  expect(Buffer.concat(await stream.toArray()).toString()).toContain(
    "client=nojs",
  );
});

test("an embedded error loads its copy action in the host page", async ({
  page,
  context,
}) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await loadFragment(page, "/error-report/late.sql");
  const alert = page.getByRole("alert");
  await alert.getByRole("button", { name: "Copy report" }).click();
  await expect(alert.getByRole("button", { name: "Copied" })).toBeVisible();
  expect(await page.evaluate(() => navigator.clipboard.readText())).toContain(
    "_sqlpage_embed=1",
  );
});
