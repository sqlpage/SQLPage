import { globSync } from "node:fs";
import path from "node:path";
import { AxeBuilder } from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import { wcagTags } from "./accessibility.ts";
import { fixturesDirectory, openFixture } from "./fixture.ts";

test.use({ reducedMotion: "reduce" });

// Existing stock-theme contrast and empty shell brand links. Keep the rules
// enabled so new violations in other fixtures still fail.
const knownViolations: Record<string, Record<string, number>> = {
  alert: { "color-contrast": 1 },
  "big-number": { "color-contrast": 2 },
  "shell-menu-link": { "link-name": 1 },
  "shell-search": { "color-contrast": 1, "link-name": 1 },
  "status-bar": { "color-contrast": 1 },
  "tab/colored": { "color-contrast": 2 },
};

for (const file of globSync("**/test.ts", { cwd: fixturesDirectory }).sort()) {
  const directory = path.dirname(file).split(path.sep).join("/");

  test(`${directory} passes axe`, async ({ page }) => {
    await openFixture(page, directory);
    const { violations } = await new AxeBuilder({ page })
      .withTags(wcagTags)
      // Most component fixtures omit the shell. The official site audits language.
      .disableRules("html-has-lang")
      .analyze();

    expect(
      violations
        .filter(
          ({ id, nodes }) =>
            nodes.length > (knownViolations[directory]?.[id] ?? 0),
        )
        .map(({ id, helpUrl, nodes }) => ({
          id,
          helpUrl,
          targets: nodes.map(({ target }) => target),
        })),
    ).toEqual([]);
  });
}
