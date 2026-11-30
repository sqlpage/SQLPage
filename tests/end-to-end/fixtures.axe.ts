import { globSync } from "node:fs";
import path from "node:path";
import { AxeBuilder } from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import { wcagTags } from "./accessibility.ts";
import { fixturesDirectory, openFixture } from "./fixture.ts";

test.use({ reducedMotion: "reduce" });

// Existing contrast failures in stock component styles.
const knownContrast: Record<string, number> = {
  alert: 1,
  "big-number": 2,
  "shell-search": 1,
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
            id !== "color-contrast" ||
            nodes.length > (knownContrast[directory] ?? 0),
        )
        .map(({ id, helpUrl, nodes }) => ({
          id,
          helpUrl,
          targets: nodes.map(({ target }) => target),
        })),
    ).toEqual([]);
  });
}
