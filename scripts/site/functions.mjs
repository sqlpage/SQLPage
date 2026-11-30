import { fields, pages, parameter } from "./content.mjs";

export function insertFunctions(seed, dir) {
  pages(dir, (name, meta, body) => {
    const f = fields(meta, [
      "icon",
      "since",
      "category",
      "summary",
      "return_type",
      "parameters",
    ]);
    seed.row(
      `INSERT INTO sqlpage_functions (name, icon, description_md, return_type, introduced_in_version, catalog_category, catalog_summary)
       VALUES (?, ?, ?, ?, ?, ?, ?)`,
      name,
      f.icon ?? null,
      body,
      f.return_type ?? null,
      f.since ?? null,
      f.category ?? null,
      f.summary ?? null,
    );
    for (const [index, entry] of (f.parameters ?? []).entries()) {
      const p = parameter(entry);
      seed.row(
        `INSERT INTO sqlpage_function_parameters ("function", "index", name, description_md, type, optional)
         VALUES (?, ?, ?, ?, ?, ?)`,
        name,
        index + 1,
        p.name,
        p.description,
        p.type,
        p.optional,
      );
    }
  });
}
