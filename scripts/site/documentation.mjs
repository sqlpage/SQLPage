import { readdirSync, readFileSync, writeFileSync } from "node:fs";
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
    // The generated rows go after the old content tables and before the search index.
    const version = 100;
    const files = readdirSync(migrations)
      .filter((f) => f.endsWith(".sql") && !f.endsWith(".down.sql"))
      .sort((a, b) => Number.parseInt(a, 10) - Number.parseInt(b, 10));
    for (const file of files) {
      const n = Number.parseInt(file, 10);
      if (n === version)
        throw new Error(`Migration ${version} is reserved: ${file}`);
      if (n < version) db.exec(readFileSync(join(migrations, file), "utf8"));
    }
    const seed = new Seed(db);
    insertDirectories(seed, content);
    insertPosts(seed, join(content, "blog"));
    insertComponents(seed, content);
    insertFunctions(seed, join(content, "functions"));
    writeFileSync(
      join(migrations, `${version}_documentation_content.sql`),
      seed.toString(),
      { flag: "wx" },
    );
  } finally {
    db.close();
  }
}
