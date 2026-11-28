import { readdirSync } from "node:fs";
import { join } from "node:path";
import { parse } from "yaml";
import { atFile, fields, pages, parameter } from "./content.mjs";

export function insertComponents(seed, content) {
  const shared = atFile(
    join(content, "shared-parameters.yaml"),
    (source) =>
      new Map(
        Array.from(parse(source, { mapAsMap: true }), ([key, value]) => [
          key,
          parameter(value),
        ]),
      ),
  );
  const dir = join(content, "components");
  pages(dir, (name, meta, body) => {
    const c = fields(meta, [
      "icon",
      "since",
      "category",
      "summary",
      "top",
      "row",
    ]);
    seed.row(
      `INSERT INTO component (name, description, icon, introduced_in_version, catalog_category, catalog_summary)
      VALUES (?, ?, ?, ?, ?, ?)`,
      name,
      body,
      c.icon ?? null,
      c.since ?? null,
      c.category ?? null,
      c.summary ?? null,
    );
    for (const [level, params] of [
      [1, c.top ?? []],
      [0, c.row ?? []],
    ]) {
      for (const entry of params) {
        const p =
          typeof entry === "string" ? shared.get(entry) : parameter(entry);
        if (!p) throw new Error(`Unknown shared parameter: ${entry}`);
        seed.row(
          `INSERT INTO parameter (component, top_level, name, type, description_md, optional)
          VALUES (?, ?, ?, ?, ?, ?)`,
          name,
          level,
          p.name,
          p.type,
          p.description,
          p.optional,
        );
      }
    }
  });
  // The foreign key on example.component checks each directory against the catalog.
  const names = readdirSync(dir, { withFileTypes: true })
    .filter((e) => e.isDirectory())
    .map((e) => e.name)
    .sort();
  for (const name of names)
    insertExamples(seed, name, join(dir, name, "examples"));
}

// Converting YAML maps to JS objects would move integer-like column names to
// the front. Converting YAML integers to JS numbers would round large IDs.
function orderedJson(value) {
  if (Array.isArray(value)) return `[${value.map(orderedJson).join(",")}]`;
  if (value instanceof Map) {
    return `{${Array.from(value, ([key, v]) => {
      if (typeof key !== "string")
        throw new Error("Expected a text key in example rows");
      return `${JSON.stringify(key)}:${orderedJson(v)}`;
    }).join(",")}}`;
  }
  if (typeof value === "bigint") return value.toString();
  if (typeof value === "number" && !Number.isFinite(value))
    throw new Error("Expected a finite JSON number");
  return JSON.stringify(value);
}

export function insertExamples(seed, name, dir) {
  pages(
    dir,
    (file, meta, caption) => {
      const number = Number(/^(\d+)-.+$/.exec(file)?.[1]);
      if (!Number.isSafeInteger(number) || number < 1)
        throw new Error(
          "Expected a positive example number, such as 04-embed.md",
        );
      const { rows } = fields(meta, ["rows"]);
      if (
        rows !== undefined &&
        (!Array.isArray(rows) || !rows.every((r) => r instanceof Map))
      )
        throw new Error("Expected a list of rows");
      seed.row(
        "INSERT INTO example (component, example_number, description, properties) VALUES (?, ?, ?, ?)",
        name,
        number,
        caption,
        rows === undefined ? null : orderedJson(rows),
      );
    },
    { intAsBigInt: true },
  );
}
