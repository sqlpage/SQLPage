import assert from "node:assert/strict";
import { text } from "node:stream/consumers";
import { type ConsoleMessage, expect, type Page, test } from "../../fixture.ts";

test.use({ timezoneId: "UTC" });

const MARKS =
  ".apexcharts-bar-area, .apexcharts-rangebar-area, .apexcharts-treemap-rect, .apexcharts-pie-area, .apexcharts-heatmap-rect, .apexcharts-series .apexcharts-marker";

const RED = "#f03e3e";
const ORANGE = "#f76707";
const GREEN = "#37b24d";

async function renderChart(page: Page, fixture: string) {
  const failures: string[] = [];
  const recordError = (message: ConsoleMessage) => {
    if (message.type() === "error") failures.push(message.text());
  };
  page.on("console", recordError);
  const response = await page.goto(`/chart/${fixture}.sql`);
  expect(response?.ok(), `loading ${response?.url()}`).toBe(true);
  await expect(page.locator("#test-chart .apexcharts-canvas")).toBeVisible();
  page.off("console", recordError);

  return page.evaluate(
    ({ failures, marks }) => {
      const container = document.getElementById("test-chart");
      if (!container) throw new Error("Chart fixture did not render");
      const drawnPerSeries = [
        ...container.querySelectorAll(".apexcharts-series[seriesName]"),
      ].map((series) => {
        const markers = [
          ...series.querySelectorAll<SVGGraphicsElement>(
            ".apexcharts-series-markers > .apexcharts-marker",
          ),
        ].map((m) => m.getBBox());
        return {
          name: series.getAttribute("seriesName"),
          lefts: markers.map((b) => Math.round(b.x)),
          heights: markers.map((b) => Math.round(b.y)),
        };
      });
      const shapes = [
        ...container.querySelectorAll<SVGGraphicsElement>(marks),
      ].map((shape) => {
        const { x, y, width, height } = shape.getBBox();
        return { x, y, width, height, fill: shape.getAttribute("fill") };
      });
      const axisLabels = [
        ...container.querySelectorAll<SVGGraphicsElement>(
          ".apexcharts-xaxis-label tspan",
        ),
      ].map((label) => {
        const { left, width } = label.getBoundingClientRect();
        return { text: label.textContent, center: left + width / 2 };
      });
      const barGroups = Object.values(
        [
          ...container.querySelectorAll<SVGGraphicsElement>(
            ".apexcharts-bar-area",
          ),
        ].reduce<Record<string, number[]>>((groups, bar) => {
          const index = bar.getAttribute("j") ?? "";
          const { left, width } = bar.getBoundingClientRect();
          const centers = groups[index] ?? [];
          centers.push(left + width / 2);
          groups[index] = centers;
          return groups;
        }, {}),
      ).map(
        (centers) => centers.reduce((sum, x) => sum + x, 0) / centers.length,
      );
      const annotated = [
        ...container.querySelectorAll(
          ".apexcharts-xaxis-annotations, .apexcharts-yaxis-annotations",
        ),
      ];
      const count = (selector: string) =>
        annotated.reduce((n, g) => n + g.querySelectorAll(selector).length, 0);
      const referenceLines = {
        lines: count("line"),
        labelBoxes: count("rect"),
        labelTexts: annotated.flatMap((g) =>
          [...g.querySelectorAll("text")].map((t) => t.textContent),
        ),
        strokes: annotated.flatMap((g) =>
          [...g.querySelectorAll("line")].map((l) => l.getAttribute("stroke")),
        ),
      };

      return {
        failures,
        axisLabels,
        rowLabels: [
          ...container.querySelectorAll(".apexcharts-yaxis-label tspan"),
        ].map((label) => label.textContent),
        dataLabels: [
          ...container.querySelectorAll(
            ".apexcharts-datalabel, .apexcharts-pie-label",
          ),
        ].map((label) => label.textContent),
        barGroups,
        drawnPerSeries,
        shapes,
        referenceLines,
      };
    },
    { failures, marks: MARKS },
  );
}

const fills = (chart: Awaited<ReturnType<typeof renderChart>>) =>
  chart.shapes.map(({ fill }) => {
    const channels = fill?.match(/^rgba\((\d+),(\d+),(\d+),[\d.]+\)$/);
    if (!channels) return fill;
    const hex = channels
      .slice(1)
      .map((c) => Number(c).toString(16).padStart(2, "0"));
    return `#${hex.join("")}`;
  });

test("legend and tooltip show markup in chart data as text", async ({
  page,
}) => {
  await renderChart(page, "text-labels");
  await expect(
    page.getByText("<b>Plan</b> & cost", { exact: true }),
  ).toBeVisible();
  await page.locator("#test-chart .apexcharts-bar-area").first().hover();
  const tooltip = page.locator("#test-chart .apexcharts-tooltip");
  await expect(tooltip).toContainText("<i>June</i>");
  await expect(tooltip).toContainText("<b>Plan</b> & cost");
});

test("linked range bar uses the native tooltip with a linked x title", async ({
  page,
}) => {
  await renderChart(page, "link");
  const bars = page.locator("#test-chart .apexcharts-rangebar-area");
  await bars.nth(1).hover();
  await expect(
    page.locator("#test-chart .apexcharts-tooltip-title a"),
  ).toHaveCount(0);
  await bars.first().hover();
  const link = page.locator("#test-chart .apexcharts-tooltip-title a");
  await expect(link).toHaveText("Alice");
  await expect(link).toHaveAttribute(
    "href",
    "/workpackage_edit.sql?workpackage_name=Design",
  );
  await link.hover();
  await expect(link).toBeVisible();
  await link.click();
  await expect(page).toHaveURL(/workpackage_edit/);
});

test("linked text x labels keep the native bar tooltip", async ({ page }) => {
  await renderChart(page, "link-bar");
  await page.locator("#test-chart .apexcharts-bar-area").first().hover();
  const tooltip = page.locator("#test-chart .apexcharts-tooltip");
  await expect(tooltip.locator(".apexcharts-tooltip-title a")).toHaveText(
    "Linked",
  );
  await expect(
    tooltip.locator(".apexcharts-tooltip-series-group.apexcharts-active"),
  ).toHaveCount(1);
  await expect(
    tooltip.locator(".apexcharts-tooltip-text-y-value a"),
  ).toHaveAttribute("href", "/linked.sql");
  await tooltip.locator(".apexcharts-tooltip-title a").click();
  await expect(page).toHaveURL(/\/linked\.sql$/);
});

test("linked date x values retain ApexCharts' native date formatting", async ({
  page,
}) => {
  await renderChart(page, "link-time");
  await page
    .locator("#test-chart .apexcharts-marker")
    .nth(1) // the center marker: '2024-03-02' AS x, 15 AS y
    .hover({ force: true }); // apexcharts displays other elements on top of the marker, we just want to hover at its position
  const title = page.locator("#test-chart .apexcharts-tooltip-title");
  await expect(title).toBeVisible();
  await expect(title).not.toContainText(/\d{13}/);
  await expect(title.locator("a")).toHaveCount(0);
  await expect(
    page.locator("#test-chart .apexcharts-tooltip-text-y-value a"),
  ).toHaveAttribute("href", "/linked.sql");
});

test("pie values link to their respective points", async ({ page }) => {
  await renderChart(page, "link-pie");
  const slices = page.locator("#test-chart .apexcharts-pie-area");
  const link = page.locator(
    "#test-chart .apexcharts-tooltip-series-group.apexcharts-active .apexcharts-tooltip-text-y-value a",
  );
  await slices.nth(0).hover();
  await expect(link).toHaveAttribute("href", "/linked.sql");
  await slices.nth(1).hover();
  await expect(link).toHaveAttribute("href", "/linked-too.sql");
});

test("the custom scatter tooltip renders a linked value", async ({ page }) => {
  await renderChart(page, "link-scatter");
  await page
    .locator("#test-chart .apexcharts-marker")
    .first()
    .hover({ force: true });
  await expect(
    page.locator("#test-chart .apexcharts-tooltip-text-y-value a"),
  ).toHaveAttribute("href", "/linked.sql");
});

test("positions complete numeric bar series on an explicit numeric axis (#733)", async ({
  page,
}) => {
  const chart = await renderChart(page, "numeric-axis");
  const xs = Array.from({ length: 12 }, (_, index) => index + 1);

  expect(chart.failures).toEqual([]);
  expect(chart.axisLabels.map(({ text }) => Number(text))).toEqual(xs);
  expect(chart.dataLabels.map(Number)).toEqual([...xs, ...xs]);
  expect(chart.barGroups).toHaveLength(xs.length);
  for (const [index, label] of chart.axisLabels.entries()) {
    const barCenter = chart.barGroups[index];
    assert.ok(barCenter !== undefined, `Bar group ${index} was drawn`);
    expect(Math.abs(label.center - barCenter)).toBeLessThan(1);
  }
});

test("keeps irregular numeric x values proportionately spaced", async ({
  page,
}) => {
  const chart = await renderChart(page, "numeric-axis-irregular");

  expect(chart.failures).toEqual([]);
  expect(chart.axisLabels.map(({ text }) => text)).toEqual([
    "0.3",
    "1.6",
    "3.0",
  ]);
  const [first, second, third] = chart.barGroups;
  assert.ok(first !== undefined && second !== undefined && third !== undefined);
  expect(third - second).toBeGreaterThan(5 * (second - first));
});

test("keeps an explicit x interval count", async ({ page }) => {
  const chart = await renderChart(page, "numeric-axis-xticks");

  expect(chart.failures).toEqual([]);
  expect(chart.axisLabels.map(({ text }) => Number(text))).toEqual([
    1, 6.5, 12,
  ]);
});

test("keeps text x values as categories", async ({ page }) => {
  const chart = await renderChart(page, "index");

  expect(chart.axisLabels.map(({ text }) => text)).toEqual([
    "Mon",
    "Tue",
    "Wed",
  ]);
});

test("keeps time series on a datetime axis", async ({ page }) => {
  const chart = await renderChart(page, "unstacked-time-series");

  // Tick spacing depends on the rendered width of the labels.
  const labels = chart.axisLabels.map(({ text }) => text).filter(Boolean);
  expect(labels).toEqual([...labels].sort());
  for (const minute of ["00", "01", "02"]) {
    expect(labels).toContainEqual(
      expect.stringMatching(`^00:${minute}:[0-5][0-9]$`),
    );
  }
  expect(chart.drawnPerSeries.map(({ lefts }) => lefts.length)).toEqual([4, 3]);
});

test.describe("time charts in Europe/Amsterdam", () => {
  test.use({ timezoneId: "Europe/Amsterdam" });

  test("skips the missing hour in spring", async ({ page }) => {
    const chart = await renderChart(page, "dst-spring-forward");
    const labels = chart.axisLabels.map(({ text }) => text);
    expect(labels).toContain("01:00");
    expect(labels).not.toContain("02:00");
    expect(labels).toContain("03:00");
  });

  test("labels both occurrences of the repeated hour", async ({ page }) => {
    const chart = await renderChart(page, "dst-fall-back");

    expect(
      chart.axisLabels.filter(({ text }) => text === "02:00"),
    ).toHaveLength(2);
  });
});

test("keeps numeric horizontal bars on their category-oriented axis", async ({
  page,
}) => {
  const chart = await renderChart(page, "numeric-horizontal-bar");

  expect(chart.rowLabels).toEqual(["1", "4", "12"]);
  expect(chart.shapes).toHaveLength(3);
});

test("keeps a rangeBar timeline on its datetime value axis", async ({
  page,
}) => {
  const chart = await renderChart(page, "range-bar");

  expect(chart.axisLabels.map(({ text }) => text)).toEqual(
    expect.arrayContaining(["01 Mar", "09 Mar"]),
  );
  expect(chart.shapes).toHaveLength(2);
});

test("draws a column chart as a vertical bar chart", async ({ page }) => {
  const chart = await renderChart(page, "column");

  expect(chart.failures).toEqual([]);
  expect(chart.shapes).toHaveLength(3);

  expect(new Set(chart.shapes.map((s) => s.x)).size).toBe(3);
  expect(new Set(chart.shapes.map((s) => s.height)).size).toBe(3);
});

test("stacks a series above the one it shares an x with", async ({ page }) => {
  const chart = await renderChart(page, "stacked-time-series");
  expect(chart.failures).toEqual([]);
  const cpu = chart.drawnPerSeries.find(({ name }) => name === "CPU");
  const gpu = chart.drawnPerSeries.find(({ name }) => name === "GPU");
  assert.ok(cpu && gpu, "Both series were drawn");

  expect(cpu.lefts).toHaveLength(5);
  expect(gpu.lefts).toEqual(cpu.lefts);
  expect(gpu.heights).toHaveLength(5);
  expect([gpu.heights[0], gpu.heights[4]]).toEqual([
    cpu.heights[0],
    cpu.heights[4],
  ]);
  const cpuHeight = cpu.heights[1];
  assert.ok(cpuHeight !== undefined, "CPU has a second point");
  expect(gpu.heights[1]).toBeLessThan(cpuHeight);
});

test("keeps a lone series in the order the query returned it (#930)", async ({
  page,
}) => {
  const chart = await renderChart(page, "out-of-order");

  expect(chart.failures).toEqual([]);
  expect(chart.axisLabels.map(({ text }) => text)).toEqual(["Q3", "Q1", "Q2"]);
  const [first, second, third] = chart.shapes;
  assert.ok(first && second && third);
  expect(first.height).toBeGreaterThan(third.height);
  expect(third.height).toBeGreaterThan(second.height);
});

test("orders by name the categories two bar series do not share (#951)", async ({
  page,
}) => {
  const chart = await renderChart(page, "disjoint-categories");

  expect(chart.failures).toEqual([]);
  expect(chart.axisLabels.map(({ text }) => text)).toEqual(["X1", "X2", "X3"]);
  expect(chart.shapes.map(({ height }) => height > 0)).toEqual([
    false,
    true,
    true,
    true,
    true,
    false,
  ]);
});

test("stacks a bar series on the categories it skipped", async ({ page }) => {
  const chart = await renderChart(page, "stacked-categories");

  expect(chart.failures).toEqual([]);
  const [a1, a2, a3, b1, b2, b3] = chart.shapes;
  assert.ok(a1 && a2 && a3 && b1 && b2 && b3);
  expect(b1.height).toBe(0);
  expect(b2.y + b2.height).toBeCloseTo(a2.y);
  expect(b3.y + b3.height).toBeCloseTo(a3.y);
});

test("draws nothing where an unstacked series has no value", async ({
  page,
}) => {
  const chart = await renderChart(page, "line-categories");
  const [a, b] = chart.drawnPerSeries;
  assert.ok(a && b, "Both series were drawn");

  expect(a.lefts).toHaveLength(3);
  expect(b.lefts).toEqual(a.lefts.slice(1));
});

test("keeps a measured zero apart from a missing value", async ({ page }) => {
  const chart = await renderChart(page, "zero-and-missing");
  const [a, b] = chart.drawnPerSeries;
  assert.ok(a && b, "Both series were drawn");

  expect(b.lefts).toEqual(a.lefts.slice(1));
});

for (const type of ["area", "scatter", "heatmap"]) {
  test(`lines up the series of a ${type} chart on a category axis`, async ({
    page,
  }) => {
    const chart = await renderChart(page, `${type}-categories`);

    expect(chart.failures).toEqual([]);
    expect(chart.axisLabels.map(({ text }) => text)).toEqual([
      "Q1",
      "Q2",
      "Q3",
    ]);
    if (type === "heatmap") {
      expect(chart.shapes.map(({ x }) => x).slice(0, 3)).toEqual(
        chart.shapes.map(({ x }) => x).slice(3),
      );
    } else {
      const [a, b] = chart.drawnPerSeries;
      assert.ok(a && b);
      expect(b.lefts).toEqual(a.lefts.slice(1));
    }
  });
}

test("keeps the bubble size of the points it lined up", async ({ page }) => {
  const chart = await renderChart(page, "bubble-categories");

  expect(chart.failures).toEqual([]);
  const visible = chart.shapes.filter(({ width }) => width >= 1);
  const [first, second, larger] = visible;
  assert.ok(first && second && larger);
  expect(visible).toHaveLength(3);
  expect(larger.x + larger.width / 2).toBeCloseTo(second.x + second.width / 2);
  expect(larger.width).toBeGreaterThan(second.width);
});

for (const format of ["PNG", "CSV"]) {
  test(`download ${format} from the chart menu with a keyboard`, async ({
    page,
  }) => {
    await renderChart(page, "treemap");
    await page.getByRole("button", { name: "Menu" }).press("Enter");
    const started = page.waitForEvent("download");
    await page
      .getByRole("menuitem", { name: `Download ${format}` })
      .press("Enter");
    const download = await started;
    expect(download.suggestedFilename()).toMatch(
      new RegExp(`\\.${format}$`, "i"),
    );
    expect(await download.failure()).toBeNull();
  });
}

test("keeps treemap labels legible on a phone and in an SVG download", async ({
  page,
}) => {
  await page.setViewportSize({ width: 390, height: 844 });
  const chart = await renderChart(page, "treemap");

  expect(chart.failures).toEqual([]);
  expect(chart.shapes).toHaveLength(4);
  const labels = page.locator("#test-chart .apexcharts-datalabel");
  await expect(labels).toHaveText([
    "United States",
    "Canada",
    "France",
    "Germany",
  ]);
  for (const label of await labels.all()) {
    await expect(label).toHaveCSS("paint-order", /^stroke/);
    await expect(label).not.toHaveCSS("stroke", "none");
    const fontSize = await label.evaluate((el) =>
      parseFloat(getComputedStyle(el).fontSize),
    );
    expect(fontSize).toBeGreaterThanOrEqual(12);
  }
  const colors = await labels.evaluateAll((elements) =>
    elements.map((el) => {
      const { fill, stroke } = getComputedStyle(el);
      return { fill, stroke };
    }),
  );
  await page.getByRole("button", { name: "Menu" }).click();
  const downloadStarted = page.waitForEvent("download");
  await page.getByRole("menuitem", { name: "Download SVG" }).click();
  const download = await downloadStarted;
  const contents = await text(await download.createReadStream());
  const exported = await page.evaluate((contents) => {
    const svg = new DOMParser().parseFromString(contents, "image/svg+xml");
    return Array.from(
      svg.querySelectorAll('text.apexcharts-datalabel[paint-order^="stroke"]'),
      (el) => ({
        fill: el.getAttribute("fill"),
        stroke: el.getAttribute("stroke"),
      }),
    );
  }, contents);
  expect(exported).toEqual(colors);
});

test("draws a rangeBar chart that asks to be stacked", async ({ page }) => {
  const chart = await renderChart(page, "stacked-range-bar");

  expect(chart.failures).toEqual([]);
  expect(chart.shapes).toHaveLength(2);
});

test("gives the tooltip title the color of the tooltip around it", async ({
  page,
}) => {
  await renderChart(page, "tooltip");
  await page.locator("#test-chart .apexcharts-inner").hover({ force: true });

  const title = page.locator("#test-chart .apexcharts-tooltip-title");
  await expect(title).toHaveText("Tue");
  const colors = await title.evaluate((el) => {
    if (!el.parentElement) throw new Error("Missing tooltip");
    return {
      title: getComputedStyle(el).color,
      tooltip: getComputedStyle(el.parentElement).color,
    };
  });

  expect(colors.title).toBe(colors.tooltip);
});

test("names the series of every bar of a range bar chart", async ({ page }) => {
  const chart = await renderChart(page, "labeled-range-bar");

  expect(chart.failures).toEqual([]);
  expect(chart.dataLabels).toEqual(["Design", "Build"]);
});

test("gives every slice of a pie chart its label and its share", async ({
  page,
}) => {
  const chart = await renderChart(page, "labeled-pie");

  expect(chart.failures).toEqual([]);
  expect(chart.dataLabels).toEqual(["Yes: 65%", "No: 35%"]);
});

test("shows series legends by default and hides them when requested", async ({
  page,
}) => {
  await renderChart(page, "stacked-time-series");
  await expect(page.locator("#test-chart .apexcharts-legend-text")).toHaveText([
    "CPU",
    "GPU",
  ]);

  await renderChart(page, "hidden-legend");
  await expect(page.locator("#test-chart .apexcharts-legend")).toBeHidden();
});

for (const { axis, fixture, labels } of [
  { axis: "y", fixture: "y-reference-band", labels: ["target", "throttling"] },
  { axis: "x", fixture: "x-reference-band", labels: ["deploy", "incident"] },
]) {
  test(`draws a ${axis} reference line and band with their labels`, async ({
    page,
  }) => {
    await renderChart(page, fixture);
    const annotations = page.locator(
      `#test-chart .apexcharts-${axis}axis-annotations`,
    );
    await expect(annotations.locator("line")).toHaveCount(1);
    await expect(
      annotations.locator(".apexcharts-annotation-rect"),
    ).toHaveCount(1);
    for (const label of labels) {
      await expect(annotations.getByText(label, { exact: true })).toBeVisible();
    }
  });
}

test("horizontal bars keep reference lines on their data axes", async ({
  page,
}) => {
  await renderChart(page, "horizontal-reference-lines");
  const down = page.locator("#test-chart .apexcharts-xaxis-annotations");
  const across = page.locator("#test-chart .apexcharts-yaxis-annotations");

  await expect(down.locator("line")).toHaveCount(1);
  await expect(down.getByText("full", { exact: true })).toBeVisible();
  await expect(across.locator("line")).toHaveCount(1);
  await expect(across.getByText("watched", { exact: true })).toBeVisible();
});

test("draws a reference line that carries no label", async ({ page }) => {
  const chart = await renderChart(page, "unlabeled-reference-lines");

  expect(chart.failures).toEqual([]);
  expect(chart.referenceLines.lines).toBe(2);
  expect(chart.referenceLines.labelBoxes).toBe(0);
  expect(chart.referenceLines.labelTexts).toEqual(["", ""]);
});

test("draws a box behind the label of a reference line that carries one", async ({
  page,
}) => {
  const chart = await renderChart(page, "labeled-reference-line");

  expect(chart.failures).toEqual([]);
  expect(chart.referenceLines.lines).toBe(1);
  expect(chart.referenceLines.labelBoxes).toBe(1);
  expect(chart.referenceLines.labelTexts).toEqual(["limit"]);
});

for (const type of [
  "bar",
  "column",
  "rangeBar",
  "pie",
  "treemap",
  "line",
  "area",
  "scatter",
  "bubble",
]) {
  test(`colors every mark of a ${type} chart from its own row`, async ({
    page,
  }) => {
    const chart = await renderChart(page, `colored-${type}`);

    expect(chart.failures).toEqual([]);
    expect(fills(chart)).toEqual([RED, GREEN]);
  });
}

test("colors each bar of a horizontal bar chart from its own row (#1228)", async ({
  page,
}) => {
  const chart = await renderChart(page, "colored-horizontal-bar");

  expect(chart.failures).toEqual([]);
  expect(fills(chart)).toEqual([RED, ORANGE, GREEN]);
});

test("leaves a heatmap, which shades its cells from their own value, alone", async ({
  page,
}) => {
  const shaded = await renderChart(page, "uncolored-heatmap");
  const colored = await renderChart(page, "colored-heatmap");

  expect(colored.failures).toEqual([]);
  expect(fills(colored)).toEqual(fills(shaded));
});

test("leaves a row without a color on the color of its series", async ({
  page,
}) => {
  const plain = await renderChart(page, "uncolored-bar");
  const mixed = await renderChart(page, "mixed-colors");

  expect(mixed.failures).toEqual([]);
  expect(fills(mixed)).toEqual([fills(plain)[0], RED]);
});

test("lets a row color override the color given to the whole chart", async ({
  page,
}) => {
  const chart = await renderChart(page, "chart-and-row-colors");

  expect(chart.failures).toEqual([]);
  expect(fills(chart)).toEqual(["#339af0", RED]);
});

test("keeps the color of the series when a row names a color SQLPage does not know", async ({
  page,
}) => {
  const plain = await renderChart(page, "uncolored-bar");
  const unknown = await renderChart(page, "unknown-colors");

  expect(unknown.failures).toEqual([]);
  expect(fills(unknown)).toEqual(fills(plain));
});

test("keeps the default palette when the chart names a color SQLPage does not know", async ({
  page,
}) => {
  const plain = await renderChart(page, "uncolored-bar");
  const unknown = await renderChart(page, "unknown-chart-color");

  expect(unknown.failures).toEqual([]);
  expect(fills(unknown)).toEqual(fills(plain));
});

test("draws a chart whose color names a built-in JavaScript property", async ({
  page,
}) => {
  const plain = await renderChart(page, "uncolored-bar");
  const chart = await renderChart(page, "builtin-chart-color");

  expect(chart.failures).toEqual([]);
  expect(fills(chart)).toEqual(fills(plain));
});

test("renders series named after built-in JavaScript properties", async ({
  page,
}) => {
  const chart = await renderChart(page, "builtin-series-names");

  expect(chart.failures).toEqual([]);
  await expect(page.locator(".apexcharts-legend-text")).toHaveText([
    "toString",
    "constructor",
  ]);
  expect(chart.shapes).toHaveLength(2);
});

test("keeps numeric series names in the order their rows came back in", async ({
  page,
}) => {
  const chart = await renderChart(page, "numeric-series-names");

  expect(chart.failures).toEqual([]);
  await expect(page.locator(".apexcharts-legend-text")).toHaveText([
    "2024",
    "2023",
    "total",
  ]);
});

test("keeps coloring reference lines from their own row", async ({ page }) => {
  const chart = await renderChart(page, "colored-reference-line");

  expect(chart.failures).toEqual([]);
  expect(chart.referenceLines.strokes).toEqual([GREEN]);
});

test("labels each axis of a bubble tooltip with its own title", async ({
  page,
}) => {
  await renderChart(page, "titled-bubble");
  await page
    .locator(".apexcharts-series .apexcharts-marker:visible")
    .nth(1)
    .hover();
  const tooltip = page.locator(".apexcharts-tooltip").filter({ visible: true });
  await expect(tooltip).toHaveText(
    /Weekday:\s*Tue\s*Hours:\s*4\s*Weight:\s*30/,
  );
});

const stages = (chart: Awaited<ReturnType<typeof renderChart>>) => {
  const drawn = chart.shapes.filter(({ width }) => width > 0);
  const widest = Math.max(...drawn.map(({ width }) => width));
  return {
    centers: drawn.map(({ x, width }) => x + width / 2),
    shares: chart.shapes.map(({ width }) => width / widest),
  };
};

const expectCentered = (centers: number[]) => {
  for (const center of centers) expect(center).toBeCloseTo(centers[0] ?? 0, 0);
};

test("draws a funnel of centered bars labeled with their conversions", async ({
  page,
}) => {
  const chart = await renderChart(page, "funnel");

  expect(chart.failures).toEqual([]);
  // The query order is neither alphabetical nor the order of a sorted axis,
  // and markup in a stage name is displayed as text.
  expect(chart.dataLabels).toEqual([
    "Visits: 200",
    "<b>Sign-ups</b> & trials: 80 (40% of previous, 40% of first)",
    "Orders: 20 (25% of previous, 10% of first)",
    "Renewals: 5 (25% of previous, 2.5% of first)",
  ]);
  const { centers, shares } = stages(chart);
  expectCentered(centers);
  for (const [i, share] of [1, 0.4, 0.1, 0.025].entries())
    expect(shares[i]).toBeCloseTo(share, 2);

  const bars = page.locator("#test-chart .apexcharts-bar-area");
  await bars.nth(1).hover();
  await expect(page.locator("#test-chart .apexcharts-tooltip")).toContainText(
    "<b>Sign-ups</b> & trials",
  );
});

test("shows a funnel stage that grew as more than 100%", async ({ page }) => {
  const chart = await renderChart(page, "funnel-growth");

  expect(chart.failures).toEqual([]);
  expect(chart.dataLabels).toEqual([
    "Leads: 50",
    "Deals: 60 (120% of previous, 120% of first)",
  ]);
  const { shares } = stages(chart);
  expect(shares[0]).toBeCloseTo(50 / 60, 2);
  expect(shares[1]).toBe(1);
});

test("shows no percentages in a funnel whose first stage is empty", async ({
  page,
}) => {
  const chart = await renderChart(page, "funnel-empty-first");

  expect(chart.failures).toEqual([]);
  expect(chart.dataLabels).toEqual(["Visits: 0", "Sign-ups: 50", "Orders: 25"]);
  expectCentered(stages(chart).centers);
});

test("compares the stages of each funnel series within that series", async ({
  page,
}) => {
  const chart = await renderChart(page, "funnel-series");

  expect(chart.failures).toEqual([]);
  await expect(page.locator("#test-chart .apexcharts-legend-text")).toHaveText([
    "Web",
    "Store",
  ]);
  // Stages keep the order of the query, and Store has no row for Visits.
  expect(chart.dataLabels).toEqual([
    "Ads: 200",
    "Visits: 100 (50% of previous, 50% of first)",
    "Orders: 20 (20% of previous, 10% of first)",
    "Ads: 50",
    "",
    "Orders: 40 (80% of previous, 80% of first)",
  ]);
  const { centers, shares } = stages(chart);
  expectCentered(centers);
  for (const [i, share] of [1, 0.5, 0.1, 0.25, 0, 0.2].entries())
    expect(shares[i]).toBeCloseTo(share, 2);
});

test("draws a funnel to scale whatever its axis options", async ({ page }) => {
  const chart = await renderChart(page, "funnel-ignored-options");

  expect(chart.failures).toEqual([]);
  expect(chart.dataLabels).toEqual([
    "2: 200",
    "10: 80 (40% of previous, 40% of first)",
    "1: 20 (25% of previous, 10% of first)",
  ]);
  expect(chart.referenceLines.lines).toBe(0);
  const { centers, shares } = stages(chart);
  expectCentered(centers);
  expect(chart.shapes[0]?.x, "the widest bar fits").toBeGreaterThanOrEqual(0);
  for (const [i, share] of [1, 0.4, 0.1].entries())
    expect(shares[i]).toBeCloseTo(share, 2);
});

test("leaves horizontal bars on their common baseline", async ({ page }) => {
  const chart = await renderChart(page, "colored-horizontal-bar");

  const [first, second, third] = chart.shapes;
  assert.ok(first && second && third);
  expect(second.x).toBeCloseTo(first.x, 0);
  expect(third.x).toBeCloseTo(first.x, 0);
  expect(chart.rowLabels).toEqual(["30 days", "60 days", "90 days"]);
  expect(chart.dataLabels).toEqual([]);
});
