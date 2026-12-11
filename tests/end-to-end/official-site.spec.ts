import { expect, type Locator, type Page, test } from "@playwright/test";
import { checkModal, checkTableFiltering } from "./component-assertions.ts";

test("Open documentation", async ({ page }) => {
  await page.goto("/");

  await expect(page).toHaveTitle(/SQLPage.*/);

  await page.getByText("Documentation", { exact: true }).first().click();
  const components = ["form", "map", "chart", "button"];
  for (const component of components) {
    await expect(
      page.getByRole("link", { name: component }).first(),
    ).toBeVisible();
  }
  const example = page.locator(".docs-example");
  await expect(example.getByRole("button", { name: "Copy SQL" })).toBeVisible();
  await expect(
    example.getByRole("link", { name: "The list component" }),
  ).toBeVisible();

  const response = await page.goto("/component.sql?component=button");
  expect(response?.status()).toBe(200);
  const poem_example = page.locator("#example-7");
  await poem_example.getByRole("textbox").fill("A test poem");
  await poem_example.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Saved poem" })).toBeVisible();
  await page.getByRole("link", { name: "Read the saved poem" }).click();
  await expect(page.getByText("A test poem", { exact: true })).toBeVisible();
});

async function expectContrast(
  locator: Locator,
  minimum: number,
  property: "color" | "outlineColor" | "marker" = "color",
) {
  await expect(locator).toBeVisible();
  const ratio = await locator.evaluate((element, property) => {
    // Normalize computed CSS colors and composite transparent fills onto their surfaces.
    const canvas = document.createElement("canvas");
    canvas.width = canvas.height = 1;
    const context = canvas.getContext("2d", { willReadFrequently: true });
    if (!context) throw new Error("Could not read computed colors");

    function luminance(ctx: CanvasRenderingContext2D) {
      const [red = 0, green = 0, blue = 0] = ctx.getImageData(0, 0, 1, 1).data;
      const linearize = (channel: number) => {
        const value = channel / 255;
        return value <= 0.04045
          ? value / 12.92
          : ((value + 0.055) / 1.055) ** 2.4;
      };
      return (
        0.2126 * linearize(red) +
        0.7152 * linearize(green) +
        0.0722 * linearize(blue)
      );
    }

    const backgrounds = [];
    for (
      let parent: Element | null = element;
      parent;
      parent = parent.parentElement
    ) {
      backgrounds.push(getComputedStyle(parent).backgroundColor);
    }
    for (const background of backgrounds.reverse()) {
      context.fillStyle = background;
      context.fillRect(0, 0, 1, 1);
    }
    const background = luminance(context);
    context.fillStyle =
      property === "marker"
        ? getComputedStyle(element, "::before").backgroundColor
        : getComputedStyle(element)[property];
    context.fillRect(0, 0, 1, 1);
    const foreground = luminance(context);
    return (
      (Math.max(foreground, background) + 0.05) /
      (Math.min(foreground, background) + 0.05)
    );
  }, property);
  expect(ratio, `contrast for ${locator}`).toBeGreaterThanOrEqual(minimum);
}

test("documentation header links stay readable on hover and focus", async ({
  page,
}) => {
  await page.goto("/components.sql");
  const header = page.getByRole("banner");
  const docs = header.getByRole("link", { name: "Docs", exact: true });
  const github = header.getByRole("link", { name: "SQLPage on GitHub" });
  for (const [link, minimum] of [
    [docs, 4.5],
    [github, 3],
  ] as const) {
    await expectContrast(link, minimum);
    await link.hover();
    await expectContrast(link, minimum);
    await page.mouse.move(0, 0);
    await link.focus();
    await expectContrast(link, minimum);
    await link.blur();
  }
});

test("active page numbers have readable contrast in every pagination style", async ({
  page,
}) => {
  await page.goto("/component.sql?component=pagination");
  const activePages = page.locator(".pagination .active > .page-link");
  await expect(activePages.first()).toBeVisible();
  for (const link of await activePages.all()) {
    await expectContrast(link, 4.5);
  }
  await expectContrast(page.locator(".pagination .page-link.disabled"), 4.5);
});

test("the official theme keeps filled controls and alerts readable", async ({
  page,
}) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("/component.sql?component=form");
  const checkedSwitch = page
    .locator(".form-switch .form-check-input:checked")
    .first();
  await expectContrast(checkedSwitch, 3, "marker");

  await page.goto("/component.sql?component=button");
  const info = page
    .getByText("Info", { exact: true })
    .and(page.locator(".btn-info"));
  await expectContrast(info, 4.5);
  await info.hover();
  await expectContrast(info, 4.5);

  await page.goto("/component.sql?component=alert");
  await expectContrast(
    page.locator(".alert-important .alert-title").first(),
    4.5,
  );
  await expectContrast(page.locator(".alert-important .alert-link"), 4.5);

  await page.goto("/component_not_found.sql?component=%27form");
  const actions = page.getByRole("alert").getByRole("link");
  await expect(actions).toHaveCount(2);
  for (const action of await actions.all()) {
    await expectContrast(action, 4.5);
    await action.hover();
    await expectContrast(action, 4.5);
  }
  await page.mouse.move(0, 0);
  await actions.first().focus();
  await page.keyboard.press("Tab");
  await expect(actions.last()).toBeFocused();
  await expectContrast(actions.last(), 4.5);
  await expectContrast(actions.last(), 3, "outlineColor");
});

test("light color swatches and homepage links have readable labels", async ({
  page,
}) => {
  await page.goto("/colors.sql");
  await expectContrast(
    page.getByRole("heading", { name: "white", exact: true }),
    4.5,
  );

  await page.goto("/");
  await expectContrast(page.locator(".demo-docs"), 4.5);
});

test("browse, filter and copy a component example on a phone", async ({
  page,
  context,
}) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("/your-first-sql-website/");
  await page
    .getByRole("navigation", { name: "Main navigation" })
    .getByRole("link", { name: "Components" })
    .click();
  const search = page.getByRole("searchbox", { name: "Search components" });
  await search.focus();
  await page.keyboard.press("Control+k");
  await expect(search).toBeFocused();
  await search.fill("table");
  await search.press("Enter");
  const catalog = page.locator("#catalog");
  await expect(
    catalog.getByRole("link", { name: "chart", exact: true }),
  ).toBeHidden();
  await catalog.getByRole("link", { name: "table", exact: true }).click();

  await page.locator("summary", { hasText: "Components" }).click();
  const topics = page.getByRole("navigation", { name: "Browse components" });
  await topics
    .getByRole("searchbox", { name: "Filter components" })
    .fill("butt");
  await expect(topics.getByRole("status")).toHaveText(/\d+ of \d+ shown/);
  await expect(
    topics.getByRole("link", { name: "chart", exact: true }),
  ).toBeHidden();
  await topics.getByRole("link", { name: "button", exact: true }).click();

  await page.locator("summary", { hasText: "On this page" }).click();
  await page
    .getByRole("navigation", { name: "On this page" })
    .getByRole("link", { name: "Examples" })
    .click();
  await expect(page).toHaveURL(/#examples$/);
  const example = page.locator("#example-1");
  await example.getByRole("button", { name: "Copy SQL" }).click();
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe(
    await example.locator("pre code").textContent(),
  );
  await expect(
    example.getByRole("button", { name: "Enabled", exact: true }),
  ).toBeVisible();
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(
    390,
  );
});

test("component examples keep inline previews and direct runnable URLs", async ({
  page,
}) => {
  await page.goto("/component.sql?component=button");
  const inline = page.locator("#example-1");
  await expect(inline.getByRole("button", { name: "Enabled" })).toBeVisible();
  await expect(inline.getByRole("button", { name: "Copy SQL" })).toBeVisible();
  await expect(inline.getByRole("link", { name: "Open demo" })).toHaveCount(0);
  await page.goto("/reference/components/button/01-button-with-link.sql");
  await expect(page.getByRole("button", { name: "Enabled" })).toBeVisible();

  await page.goto("/component.sql?component=shell");
  const standalone = page.locator("#example-1");
  await expect(standalone.getByRole("heading", { name: "Result" })).toHaveCount(
    0,
  );
  await standalone.getByRole("link", { name: "Open demo" }).click();
  await expect(page).toHaveTitle("SQLPage: SQL websites");

  await page.goto("/component.sql?component=cookie");
  await page
    .locator("#example-1")
    .getByRole("link", { name: "Open demo" })
    .click();
  await expect(page.getByText(/Color received.*no cookie yet/)).toBeVisible();
  await page.getByRole("button", { name: "Set cookie and reload" }).click();
  await expect(
    page.getByText(/Color received from your browser: green/),
  ).toBeVisible();

  await page.goto("/component.sql?component=form");
  const walkthrough = page.locator("#example-1");
  await expect(
    walkthrough.getByRole("heading", { name: "Result" }),
  ).toHaveCount(0);
  await walkthrough.getByRole("link", { name: /Try the form/ }).click();
  await page.getByLabel("Sample name").fill("My sample");
  await page.getByRole("button", { name: "Save entry" }).click();
  await expect(page.getByText("My sample", { exact: true })).toBeVisible();
});

test("the page outline follows fragment links and scrolling", async ({
  page,
}) => {
  await page.goto("/documentation.sql#reference");
  const outline = page.getByRole("navigation", { name: "On this page" });
  const current = outline.locator('[aria-current="location"]');
  await expect(current).toHaveText("Reference");

  await outline.getByRole("link", { name: "Anatomy of a SQL page" }).click();
  await expect(current).toHaveText("Anatomy of a SQL page");
  await page.evaluate(() =>
    window.scrollTo(0, document.documentElement.scrollHeight),
  );
  await expect(current).toHaveText("Guides");
  await page.evaluate(() => window.scrollTo(0, 0));
  await expect(current).toHaveText("Overview");
});

test.describe("function catalog without JavaScript", () => {
  test.use({ javaScriptEnabled: false });

  test("search by qualified name, narrow by category and clear an empty result", async ({
    page,
  }) => {
    await page.goto("/functions.sql");
    const search = page.getByRole("searchbox", { name: "Search functions" });
    const catalog = page.locator("#catalog");
    const entry = catalog.getByRole("link", {
      name: "url_encode",
      exact: true,
    });
    const query = "SQLPage.url_encode()";
    await search.fill(query);
    await search.press("Enter");
    await expect(entry).toBeVisible();
    await expect(
      catalog.getByRole("link", { name: "exec", exact: true }),
    ).toBeHidden();

    const category = page.getByRole("navigation", { name: "Categories" });
    await category.getByRole("link", { name: /Links and routing/ }).click();
    const filters = new URL(page.url()).searchParams;
    expect(filters.get("q")).toBe(query);
    expect(filters.get("category")).toBeTruthy();
    await expect(entry).toBeVisible();

    await search.fill("%__%");
    await search.press("Enter");
    expect(new URL(page.url()).searchParams.get("category")).toBe(
      filters.get("category"),
    );
    await expect(entry).toBeHidden();
    await page
      .getByRole("link", { name: "Clear filters", exact: true })
      .click();
    await expect(search).toHaveValue("");
    expect(new URL(page.url()).searchParams.has("category")).toBe(false);
    await entry.click();
    await expect(page.getByRole("heading", { level: 1 })).toContainText(
      "sqlpage.url_encode(",
    );
  });
});

for (const [width, layout, themeQuery] of [
  // The docs theme already gives Tabler's header cells an opaque background.
  [1680, "side by side", "&theme=light"],
  [390, "stacked", ""],
] as const) {
  test(`the frozen table scrolls within a ${layout} example at ${width}px`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 900 });
    await page.goto(`/component.sql?component=table${themeQuery}`);
    const table = page.locator(".table-freeze-columns");
    const example = page.locator(".docs-example").filter({ has: table });
    const source = await example.locator(".docs-example-source").boundingBox();
    const result = await example.locator(".docs-example-result").boundingBox();
    if (!source || !result) throw new Error("Missing example panels");

    if (layout === "side by side") {
      expect(source.x + source.width).toBeLessThanOrEqual(result.x + 1);
      expect(source.y).toBeCloseTo(result.y, 0);
    } else {
      expect(source.y + source.height).toBeLessThanOrEqual(result.y + 1);
      expect(source.x).toBeCloseTo(result.x, 0);
    }

    const frozen = table.getByRole("columnheader").first();
    expect(await frozen.evaluate((cell) => cell.clientWidth)).toBeGreaterThan(
      100,
    );
    const frozenLeft = () =>
      frozen.evaluate((cell) => cell.getBoundingClientRect().left);
    const start = await frozenLeft();
    const scrolled = await table.evaluate((element) => {
      element.scrollLeft = 160;
      return element.scrollLeft;
    });
    expect(scrolled).toBeGreaterThan(0);
    expect(await frozenLeft()).toBeCloseTo(start, 0);
    const headerAlpha = await frozen.evaluate((cell) => {
      const pixel = document.createElement("canvas").getContext("2d");
      const header = cell.closest("thead");
      if (!pixel || !header) throw new Error("Missing canvas or table header");
      for (const layer of [header, cell]) {
        pixel.fillStyle = getComputedStyle(layer).backgroundColor;
        pixel.fillRect(0, 0, 1, 1);
      }
      return pixel.getImageData(0, 0, 1, 1).data[3];
    });
    expect(headerAlpha).toBe(255);
    expect(
      await page.evaluate(() => document.documentElement.scrollWidth),
    ).toBe(width);
  });
}

test("search a guide and follow its link to the function reference", async ({
  page,
}) => {
  await page.goto("/documentation.sql");
  const search = page.getByRole("searchbox", {
    name: "Search documentation",
    exact: true,
  });
  const guides = page
    .getByRole("navigation", { name: "Main navigation" })
    .getByRole("link", { name: "Guides" });
  await guides.focus();
  await page.keyboard.press("Control+k");
  await expect(search).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(guides).toBeFocused();
  await page.keyboard.press("Meta+k");
  await expect(search).toBeFocused();
  await search.fill("first website");
  await search.press("Enter");
  await expect(page.getByRole("searchbox")).toHaveCount(1);
  await expect(search).toHaveValue("first website");
  await page
    .getByRole("list", { name: "Search results" })
    .getByRole("link", { name: /Your first website/ })
    .click();
  await page.getByRole("link", { name: "Read request variables" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    /sqlpage\.variables\(/,
  );
});

test("tutorial code can be selected when clipboard writes are blocked", async ({
  page,
}) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, "clipboard", { value: undefined });
  });
  await page.goto("/your-first-sql-website/");
  const copy = page
    .getByRole("button", { name: "Copy code", exact: true })
    .first();
  await copy.click();
  const block = page.locator("pre").first();
  await expect(block).toBeFocused();
  expect(
    await page.evaluate(() => window.getSelection()?.getRangeAt(0).toString()),
  ).toBe(await block.locator("code").textContent());
  await expect(
    page.getByRole("button", { name: "Code selected. Use Copy." }),
  ).toBeVisible();
});

test("switch installation target and copy its command on a phone", async ({
  page,
  context,
}) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.setViewportSize({ width: 320, height: 700 });
  await page.goto("/your-first-sql-website/?os=macos#download");
  const installer = page.locator("#download");
  await expect(
    installer.getByText("brew install sqlpage", { exact: true }),
  ).toBeVisible();

  await installer
    .getByRole("navigation", { name: "Installation target" })
    .getByRole("link", { name: "Windows", exact: true })
    .press("Enter");
  const download = installer.getByRole("link", {
    name: "Download sqlpage-windows.zip for Windows x64",
  });
  await expect(download).toHaveAttribute("href", /\/sqlpage-windows\.zip$/);
  await expect(
    installer.getByRole("link", { name: "sqlpage-windows.zip", exact: true }),
  ).toHaveAttribute("href", /\/sqlpage-windows\.zip$/);
  await installer
    .getByRole("navigation", { name: "Installation method" })
    .getByRole("link", { name: "Scoop", exact: true })
    .click();
  await expect(page).toHaveURL(/method=scoop/);
  expect(new URL(page.url()).hash).toBe("#download");
  await installer.getByRole("button", { name: /copy/i }).press("Enter");
  await expect
    .poll(() => page.evaluate(() => navigator.clipboard.readText()))
    .toBe("scoop install sqlpage");
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(
    320,
  );

  await page.goBack();
  await expect(download).toBeVisible();
});

test("download the AWS Lambda archive from the installation widget", async ({
  page,
}) => {
  await page.setViewportSize({ width: 320, height: 700 });
  await page.goto("/your-first-sql-website/?os=windows#download");
  const installer = page.locator("#download");
  const lambda = installer
    .getByRole("navigation", { name: "Installation target" })
    .getByRole("link", { name: "AWS Lambda" });
  await lambda.click();
  await expect(lambda).toHaveAttribute("aria-current", "true");
  const archive = installer.getByRole("link", {
    name: "sqlpage-aws-lambda.zip",
    exact: true,
  });
  await expect(archive).toHaveAttribute("href", /\/sqlpage-aws-lambda\.zip$/);
  await expect(
    installer.getByText("provided.al2023", { exact: true }),
  ).toBeVisible();
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(
    320,
  );
});

test.describe("installation without JavaScript", () => {
  test.use({ javaScriptEnabled: false });

  test("follow a platform link and reopen a bookmarked method", async ({
    page,
  }) => {
    await page.goto("/your-first-sql-website/?os=windows#download");
    const installer = page.locator("#download");
    await installer
      .getByRole("navigation", { name: "Installation target" })
      .getByRole("link", { name: "Linux", exact: true })
      .click();
    await expect(
      installer.getByRole("link", { name: "sqlpage-linux.tgz", exact: true }),
    ).toHaveAttribute("href", /\/sqlpage-linux\.tgz$/);
    await installer
      .getByRole("navigation", { name: "Installation method" })
      .getByRole("link", { name: "Docker", exact: true })
      .click();
    await page.reload();
    await expect(
      installer.locator("code").filter({ hasText: "docker run" }),
    ).toBeVisible();
    await expect(
      installer.getByRole("link", { name: "macOS", exact: true }),
    ).toHaveAttribute("href", "?os=macos&method=docker#download");
    await expect(installer.getByRole("button", { name: /copy/i })).toHaveCount(
      0,
    );
  });
});

test("chart documentation renders its examples without browser errors", async ({
  page,
}) => {
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("console", (message) => {
    if (message.type() === "error") errors.push(message.text());
  });

  await test.step("Open the chart reference", async () => {
    await page.goto("/documentation.sql?component=chart#component");
    await expect(
      page.getByRole("heading", { name: "The chart component", exact: true }),
    ).toBeVisible();
  });

  await test.step("Render every inline and embedded example", async () => {
    // Work around Chromium's slow :has() invalidation on this many-chart page.
    // https://issues.chromium.org/issues/576187899
    await expect(page.getByText("Loading...")).toHaveCount(0, {
      timeout: 15_000,
    });
    const examples = page.locator(
      '[data-sqlpage-js*="apexcharts."], [data-embed]',
    );
    await expect(examples.first()).toBeVisible();
    for (const example of await examples.all()) {
      await expect(example.locator(".apexcharts-canvas")).toBeVisible();
    }
  });

  await test.step("Read the Expenses export menu with the keyboard", async () => {
    const expenses = page.locator(".card").filter({
      has: page.getByRole("heading", { name: "Expenses", exact: true }),
    });
    const toggle = expenses.getByRole("button", { name: "Menu", exact: true });
    const menu = expenses.getByRole("menu");
    await toggle.press("ArrowDown");
    await expect(
      menu.getByRole("menuitem", { name: "Download SVG" }),
    ).toBeFocused();
    await page.keyboard.press("ArrowDown");
    const option = menu.getByRole("menuitem", { name: "Download PNG" });
    await expect(option).toBeFocused();

    // Pointer and keyboard navigation should use the same dark item highlight.
    const otherOption = menu.getByRole("menuitem", { name: "Download CSV" });
    await otherOption.hover();
    const hoverColor = await otherOption.evaluate(
      (el) => getComputedStyle(el).backgroundColor,
    );
    await expect(option).toHaveCSS("background-color", hoverColor);

    await page.keyboard.press("Escape");
    await expect(
      expenses.getByRole("button", {
        name: "Menu",
        exact: true,
        expanded: false,
      }),
    ).toBeFocused();
  });
  expect(errors).toEqual([]);
});

for (const width of [320, 390]) {
  test(`treemap country and region labels fit the ${width}px preview`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 844 });
    await page.goto("/component.sql?component=chart");
    const plot = page.locator(".card").filter({
      has: page.getByRole("heading", {
        name: "Quarterly Results By Region (in k$)",
        exact: true,
      }),
    });
    await expect(plot.getByText("Japan", { exact: true })).toBeVisible();
    const clipped = await plot
      .locator(".apexcharts-series")
      .evaluateAll((groups) => {
        const clipped: string[] = [];
        for (const group of groups) {
          const tiles = [...group.querySelectorAll(".apexcharts-treemap-rect")];
          const right = Math.max(
            ...tiles.map((tile) => tile.getBoundingClientRect().right),
          );
          const title = group.querySelector(":scope > text");
          const badge = title?.previousElementSibling;
          if (title && badge && badge.getBoundingClientRect().right > right + 1)
            clipped.push(title.textContent ?? "");
          for (const label of group.querySelectorAll(
            ".apexcharts-data-labels > text",
          )) {
            const tile =
              label.parentElement?.previousElementSibling?.getBoundingClientRect();
            const text = label.getBoundingClientRect();
            if (!tile || text.left < tile.left || text.right > tile.right)
              clipped.push(label.textContent ?? "");
          }
        }
        return clipped;
      });
    expect(clipped).toEqual([]);
  });
}

test("map marker titles are readable when opened in the dark theme", async ({
  page,
}) => {
  await page.goto("/documentation.sql?component=map#component");
  await expect(page.getByText("Loading...")).not.toBeVisible();
  const marker = page.locator('.leaflet-marker-icon[title="New Delhi"]');
  await marker.click();
  const popup = page.locator(".leaflet-popup");
  await expectContrast(popup.getByRole("heading", { name: "New Delhi" }), 4.5);
  await expectContrast(popup.getByRole("button", { name: "Close popup" }), 4.5);
});

test("the toast documentation example can be dismissed", async ({ page }) => {
  await page.goto("/documentation.sql?component=toast#component");
  const notification = page.getByText("This is a SQLPage toast", {
    exact: true,
  });
  await expect(notification).toBeVisible();
  await page.getByRole("button", { name: "Close notification" }).click();
  await expect(notification).toBeHidden();
});

test("the layout demo keeps its brand when switching to a sidebar", async ({
  page,
}) => {
  await page.goto("/examples/layouts.sql?layout=fluid");
  const header = page.locator("#sqlpage_header");
  const brand = header.getByRole("link", { name: "SQLPage", exact: true });
  await expect(brand).toBeVisible();

  await page.getByRole("link", { name: /Sidebar Display menu/ }).click();
  await expect(page).toHaveTitle("Shell layouts | SQLPage");
  await expect(brand).toBeVisible();
  await expect(brand.locator("img")).toHaveCSS("filter", "none");
  await expect(brand).toHaveAttribute("href", "/");
  expect(await brand.evaluate((el) => el.scrollWidth <= el.clientWidth)).toBe(
    true,
  );
});

test("form example", async ({ page }) => {
  await page.goto("/examples/multistep-form");
  // Single selection matching the value or label
  await page.getByLabel("From").selectOption("Paris");
  await page.getByText("Next").click();
  await page.getByLabel(/\bTo\b/).selectOption("Mexico");
  await page.getByText("Next").click();
  await page.getByLabel("Number of Adults").fill("1");
  await page.getByText("Next").click();
  await page.getByLabel("Passenger 1 (adult)").fill("John Doe");
  await page.getByText("Book the flight").click();
  await expect(page.getByText("John Doe").first()).toBeVisible();
});

test("File upload", async ({ page }) => {
  await page.goto("/your-first-sql-website");
  await page.getByRole("link", { name: "Examples", exact: true }).click();
  await page.getByText("File uploads").click();
  const my_svg = '<svg><text y="20">Hello World</text></svg>';
  const buffer = Buffer.from(my_svg);
  await page.getByLabel("Picture").setInputFiles({
    name: "small.svg",
    mimeType: "image/svg+xml",
    buffer,
  });
  await page.getByRole("button", { name: "Upload picture" }).click();
  await expect(
    page.locator("img[src^=data]").first().getAttribute("src"),
  ).resolves.toBe(`data:image/svg+xml;base64,${buffer.toString("base64")}`);
});

test("login labels target the fields in their own example", async ({
  page,
}) => {
  await page.goto("/component.sql?component=login");
  const forms = page.locator(".docs-example-output form");
  await expect(forms).toHaveCount(2);
  await expect(forms.locator("[autofocus], :focus")).toHaveCount(0);
  for (const form of await forms.all()) {
    await expect(form.getByLabel("Username", { exact: true })).toHaveAttribute(
      "name",
      "username",
    );
    await expect(form.getByLabel(/^Password/)).toHaveAttribute(
      "name",
      "password",
    );
  }
  await expect(forms.first().getByLabel("Remember me")).toHaveAttribute(
    "name",
    "remember",
  );
});

test("Authentication example", async ({ page, request }) => {
  const unauthorized = await request.get(
    "/examples/authentication/basic_auth.sql",
  );
  expect(unauthorized.status()).toBe(401);
  expect(await unauthorized.text()).toContain("Unauthorized");

  await page.goto("/examples/authentication/login.sql");
  await expect(page.locator("h1", { hasText: "Authentication" })).toBeVisible();

  const usernameInput = page.getByLabel("Username");
  const passwordInput = page.getByLabel("Password");
  const loginButton = page.getByRole("button", { name: "Log in" });

  await expect(usernameInput).toBeVisible();
  await expect(usernameInput).toBeFocused();
  await expect(passwordInput).toBeVisible();
  await expect(loginButton).toBeVisible();

  await usernameInput.fill("admin");
  await passwordInput.fill("admin");
  await loginButton.click();

  await expect(page.getByText("You are logged in as admin")).toBeVisible();
});

test("table filtering (page)", async ({ page }) => {
  await page.goto("/documentation.sql?component=table");
  await checkTableFiltering(page);
});

async function checkNoConsoleErrors(page: Page, component: string) {
  const errors: string[] = [];
  page.on("console", (msg) => {
    if (msg.type() === "error") {
      errors.push(msg.text());
    }
  });

  await page.goto(`/documentation.sql?component=${component}`);
  await page.waitForLoadState();

  expect(errors).toHaveLength(0);
}

test("no console errors on table page", async ({ page }) => {
  await checkNoConsoleErrors(page, "table");
});

test("no console errors on map page", async ({ page }) => {
  await checkNoConsoleErrors(page, "map");
});

test("no console errors on card page", async ({ page }) => {
  // The card embeds a third-party player whose scripts log their own errors.
  await page.route("https://www.youtube.com/embed/**", (route) =>
    route.fulfill({ status: 204 }),
  );
  await checkNoConsoleErrors(page, "card");
});

test("CSP issues unique nonces per request", async ({ page }) => {
  const csp1 = await (await page.goto("/"))?.headerValue(
    "content-security-policy",
  );
  const csp2 = await (await page.reload())?.headerValue(
    "content-security-policy",
  );

  expect(csp1, `check if ${csp1} != ${csp2}`).not.toEqual(csp2);
});

test("form component documentation", async ({ page }) => {
  await page.goto("/component.sql?component=form");

  const componentForm = page.locator("form", {
    has: page.getByRole("radio", { name: "Chart" }),
  });

  await expect(componentForm).toBeVisible();

  const mapRadio = componentForm.getByRole("radio", { name: "Map" });
  await expect(mapRadio).toHaveValue("map");
  await expect(mapRadio).toBeChecked();

  await componentForm.getByLabel("Chart").click({ force: true });
  await componentForm.getByRole("button", { name: "Submit" }).click();

  await expect(
    page.getByRole("heading", { name: /chart/i, level: 1 }),
  ).toBeVisible();
});

for (const { example, fieldName, submittedValue } of [
  { example: 7, fieldName: "component[]", submittedValue: '["form","map"]' },
  { example: 15, fieldName: "component", submittedValue: "map" },
]) {
  test(`remote select submits ${fieldName} from form example ${example}`, async ({
    page,
  }) => {
    await page.goto(`/component.sql?component=form#example-${example}`);

    const form = page.locator(`#example-${example}`).locator("form");
    const select = form.locator(`select[name="${fieldName}"]`);
    const input = form.locator('input[role="combobox"]');
    const selected = (label: string) =>
      form
        .getByText(label, { exact: true })
        .and(form.locator(":not(option)"))
        .filter({ visible: true });
    const focus = (label: string) =>
      fieldName === "component[]" ? input.click() : selected(label).click();

    await expect(select).toHaveValue("form");
    await expect(selected("Form")).toBeVisible();
    await focus("Form");
    await Promise.all([
      page.waitForResponse((response) => {
        const url = new URL(response.url());
        return (
          url.pathname === "/examples/from_component_options_source.sql" &&
          url.searchParams.get("category") === "component" &&
          url.searchParams.get("search") === "form"
        );
      }),
      input.fill("form"),
    ]);
    await input.blur();
    await expect(selected("form")).toBeVisible();
    await expect(select).toHaveValue("form");

    await focus("form");
    await input.fill("map");
    await form.getByRole("option", { name: "map", exact: true }).click();
    await form.getByRole("button", { name: "Submit" }).click();
    await expect(
      page.getByText(`:component = ${submittedValue}`, { exact: true }),
    ).toBeVisible();
  });
}

test("form type=select searchable=true", async ({ page }) => {
  await page.goto("/examples/form");

  const form = page.locator("form").filter({
    has: page.locator('select[name="region"]'),
  });
  const regionSelect = form.locator('select[name="region"]');
  const regionField = form.locator("label").filter({
    has: page.locator('select[name="region"]'),
  });
  const regionCombobox = regionField.locator('input[role="combobox"]');
  const dropdown = regionField.getByRole("listbox");
  const selectedRegion = (name: string) =>
    regionField.getByText(name, { exact: true }).filter({ visible: true });

  await expect(selectedRegion("North America")).toBeVisible();
  await expect(regionSelect).toHaveValue("NA");

  await selectedRegion("North America").click();
  await expect(dropdown).toBeVisible();
  await expect(dropdown.getByRole("option")).toHaveCount(3);

  await regionCombobox.fill("south");
  await expect(dropdown.getByRole("option")).toHaveCount(1);
  const southAmerica = dropdown.getByRole("option", {
    name: "South America",
    exact: true,
  });
  await expect(southAmerica).toBeVisible();

  await southAmerica.click();
  await page.evaluate(
    () =>
      new Promise<void>((resolve) =>
        requestAnimationFrame(() => requestAnimationFrame(() => resolve())),
      ),
  );
  await expect(dropdown).not.toBeVisible();
  await expect(regionCombobox).toHaveAttribute("aria-expanded", "false");
  await expect(regionSelect).toHaveValue("SA");
  await expect(selectedRegion("South America")).toBeVisible();

  const terms = form.getByLabel("I accept the terms and conditions");
  await form
    .locator("label")
    .filter({ has: page.locator('input[name="terms"]') })
    .click();
  await expect(terms).toBeChecked();
  await form.getByRole("button", { name: /submit/i }).click();

  await expect(page).toHaveURL(/\/examples\/show_variables\.sql$/);
  await expect(page.getByText(":region = SA", { exact: true })).toBeVisible();
});

test("modal (page)", async ({ page }) => {
  await page.goto("/documentation.sql?component=modal#component");
  await checkModal(page);
});

test("table action buttons - edit_url and delete_url", async ({ page }) => {
  await page.goto("/documentation.sql?component=table");
  const tableSection = page.locator(".table-responsive", {
    has: page.getByRole("cell", { name: "Website", exact: true }),
  });

  const editButton = tableSection.getByTitle("Edit").first();
  await expect(editButton).toBeVisible();
  await expect(editButton).toHaveAttribute("href", /action=edit&id=\d+/);

  const deleteButton = tableSection.getByTitle("Delete").first();
  await expect(deleteButton).toBeVisible();
  await expect(deleteButton).toHaveAttribute("href", /action=delete&id=\d+/);
});

test("table action buttons - custom_actions", async ({ page }) => {
  await page.goto("/documentation.sql?component=table");
  const tableSection = page.locator(".table-responsive", {
    has: page.getByRole("cell", { name: "Website", exact: true }),
  });

  const detailsButton = tableSection.getByTitle("Details").first();
  await expect(detailsButton).toBeVisible();
  await expect(detailsButton).toHaveAttribute("href", /record\.sql\?id=\d+/);
});

test("table action buttons - _sqlpage_actions", async ({ page }) => {
  await page.goto("/documentation.sql?component=table");
  const tableSection = page.locator(".table-responsive", {
    has: page.getByRole("cell", { name: "Website", exact: true }),
  });

  const pdfButtons = tableSection.getByTitle("View presentation");
  await expect(pdfButtons.first()).toBeVisible();
  await expect(pdfButtons).toHaveCount(3);

  const firstPdfButton = pdfButtons.first();
  await expect(firstPdfButton).toHaveAttribute(
    "href",
    "/pgconf/2024-sqlpage-badass.pdf",
  );

  const setInUseButton = tableSection.getByTitle("Start using");
  await expect(setInUseButton).toBeVisible();
  await expect(setInUseButton).toHaveAttribute("href", /id=1&action=use/);

  const retireButton = tableSection.getByTitle("Retire");
  await expect(retireButton).toBeVisible();
  await expect(retireButton).toHaveAttribute("href", /id=2&action=delete/);
});

test("table action buttons - disabled action", async ({ page }) => {
  await page.goto("/documentation.sql?component=table");
  const tableSection = page.locator(".table-responsive", {
    has: page.getByRole("cell", { name: "Website", exact: true }),
  });

  const viewPresentationButtons = tableSection.getByTitle("View presentation");
  await expect(viewPresentationButtons).toHaveCount(3);

  const archive = tableSection.getByRole("row").filter({
    has: page.getByRole("cell", { name: "Archive", exact: true }),
  });
  const action = archive.getByRole("cell").last();
  await expect(action).toBeEmpty();
  await expect(action.getByRole("link")).toHaveCount(0);
});
