import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { insertComponents } from "./components.mjs";
import { fields, pages, text } from "./content.mjs";
import { insertDirectories } from "./directories.mjs";
import { insertFunctions } from "./functions.mjs";

// Let SQLite quote bound values for the migration exactly as it executed them.
export class Seed {
  #sql = [];
  constructor(db) {
    this.db = db;
  }
  script(sql) {
    this.db.exec(sql);
    this.#sql.push(`${sql}\n`);
  }
  row(sql, ...values) {
    if (values.some((v) => typeof v === "string" && v.includes("\0")))
      throw new Error("NUL byte in SQL text value");
    const statement = this.db.prepare(sql);
    statement.run(...values);
    this.#sql.push(`${statement.expandedSQL};\n`);
  }
  toString() {
    return this.#sql.join("");
  }
}

export function insertPosts(seed, dir) {
  pages(dir, (_, meta, body) => {
    const p = fields(meta, [
      "title",
      "date",
      "icon",
      "summary",
      "external_url",
    ]);
    const external = p.external_url ?? null;
    if (external !== null) text(external, "external_url");
    if (Boolean(external) === Boolean(body))
      throw new Error(
        "A post needs either Markdown content or an external_url",
      );
    seed.row(
      "INSERT INTO blog_posts (title, created_at, icon, description, external_url, content) VALUES (?, ?, ?, ?, ?, ?)",
      text(p.title, "title"),
      text(p.date, "date"),
      text(p.icon, "icon"),
      text(p.summary, "summary"),
      external,
      body || null,
    );
  });
}

export function writeDocumentation(content, migrations) {
  const db = new DatabaseSync(":memory:");
  try {
    const seed = new Seed(db);
    seed.script(readFileSync(new URL("./schema.sql", import.meta.url), "utf8"));
    insertDirectories(seed, content);
    insertPosts(seed, join(content, "blog"));
    insertComponents(seed, content);
    insertConfiguration(seed);
    insertFunctions(seed, join(content, "functions"));
    seed.script(readFileSync(new URL("./search.sql", import.meta.url), "utf8"));
    writeFileSync(join(migrations, "01_documentation.sql"), seed.toString(), {
      flag: "wx",
    });
  } finally {
    db.close();
  }
}

function insertConfiguration(seed) {
  const rows = execFileSync(
    "cargo",
    [
      "run",
      "--quiet",
      "--locked",
      "--features",
      "config-schema",
      "--example",
      "configuration_reference",
    ],
    {
      cwd: new URL("../../", import.meta.url),
      encoding: "utf8",
      stdio: ["ignore", "pipe", "inherit"],
    },
  );
  for (const { name, type, default_md, description_md } of JSON.parse(rows)) {
    seed.row(
      "INSERT INTO config_option (name, type, default_md, description_md) VALUES (?, ?, ?, ?)",
      name,
      type,
      default_md,
      description_md,
    );
  }
}
