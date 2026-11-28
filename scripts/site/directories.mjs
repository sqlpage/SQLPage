import { readdirSync } from "node:fs";
import { resolve } from "node:path";
import { collection, fields, text } from "./content.mjs";

export function insertDirectories(seed, content) {
  collection(content, "categories.yaml", (item) => {
    const c = fields(item, ["id", "title", "sort_order"]);
    if (!Number.isSafeInteger(c.sort_order))
      throw new Error("Expected an integer sort_order");
    seed.row(
      "INSERT INTO reference_category (id, title, sort_order) VALUES (?, ?, ?)",
      text(c.id, "id"),
      text(c.title, "title"),
      c.sort_order,
    );
  });
  collection(content, "guides.yaml", (item) => {
    const g = fields(item, ["sort_order", "title", "link", "description"]);
    if (!Number.isSafeInteger(g.sort_order))
      throw new Error("Expected an integer sort_order");
    seed.row(
      "INSERT INTO guide (sort_order, title, link, description) VALUES (?, ?, ?, ?)",
      g.sort_order,
      text(g.title, "title"),
      text(g.link, "link"),
      text(g.description, "description"),
    );
  });
  const folders = new Set(
    readdirSync(resolve(content, "../.."), { withFileTypes: true })
      .filter((entry) => entry.isDirectory())
      .map((entry) => entry.name),
  );
  collection(content, "projects.yaml", (item) => {
    const p = fields(item, ["title", "folder", "db_engine", "description"]);
    if (!folders.has(p.folder))
      throw new Error(`No example directory named ${p.folder}`);
    seed.row(
      "INSERT INTO example_cards (title, folder, db_engine, description) VALUES (?, ?, ?, ?)",
      text(p.title, "title"),
      p.folder,
      p.db_engine ?? null,
      text(p.description, "description"),
    );
  });
}
