import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { DatabaseSync } from "node:sqlite";
import test from "node:test";
import { writeDocumentation } from "../../scripts/site/documentation.mjs";

test("the published seed is reproducible and replays with searchable reference links", (t) => {
  const root = resolve(import.meta.dirname, "../..");
  const dir = mkdtempSync(join(tmpdir(), "sqlpage-seed-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  writeDocumentation(join(root, "examples/official-site/content"), dir);
  const seed = readFileSync(
    join(root, "target/official-site/sqlpage/migrations/01_documentation.sql"),
    "utf8",
  );
  assert.ok(
    seed === readFileSync(join(dir, "01_documentation.sql"), "utf8"),
    "Rebuilding changed the seed",
  );
  const db = new DatabaseSync(":memory:");
  t.after(() => db.close());
  db.exec(seed);
  const search =
    db.prepare(`SELECT page || '#' || fragment AS link FROM documentation_fts
    WHERE documentation_fts MATCH ? AND title = ?`);
  assert.equal(
    search.get("embed", "table component: embed").link,
    "/component.sql?component=table#top-level-parameters-embed",
  );
  assert.equal(
    search.get("listen_on", "listen_on").link,
    "/configuration#listen_on",
  );
  const { source } = db
    .prepare(
      "SELECT source FROM example_with_source WHERE component = 'table' AND example_number = 4",
    )
    .get();
  assert.match(source, /'Chart' as "embed"/);
});
