import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import test from "node:test";
import { insertExamples } from "../../scripts/site/components.mjs";
import { Seed } from "../../scripts/site/documentation.mjs";

test("example links and copied SQL retain authored numbers, column order and large integers", (t) => {
  const dir = mkdtempSync(join(tmpdir(), "sqlpage-examples-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  writeFileSync(
    join(dir, "04-result.md"),
    `---
rows:
  - component: text
    contents: Reader's choice
    "2": 9007199254740993
    "1": 42
---
Result`,
  );
  writeFileSync(join(dir, "01-notes.md"), "Just a note.");
  const db = new DatabaseSync(":memory:");
  t.after(() => db.close());
  db.exec(
    readFileSync(
      new URL("../../scripts/site/schema.sql", import.meta.url),
      "utf8",
    ),
  );
  db.exec("INSERT INTO component (name, description) VALUES ('text', '')");
  const seed = new Seed(db);
  insertExamples(seed, "text", dir);
  db.exec("DELETE FROM example");
  db.exec(seed.toString());
  const rows = db.prepare(
    "SELECT example_number, description, properties FROM example_with_source ORDER BY example_number",
  );
  rows.setReturnArrays(true);
  assert.deepEqual(rows.all(), [
    [1, "Just a note.", null],
    [
      4,
      "Result",
      `[{"component":"text","contents":"Reader's choice","2":9007199254740993,"1":42}]`,
    ],
  ]);
  db.exec("DELETE FROM example WHERE example_number = 1");
  const { source } = db
    .prepare(
      "SELECT source FROM example_with_source WHERE component = 'text' AND example_number = 4",
    )
    .get();
  assert.match(source, /9007199254740993 as "2",\s+42 as "1"/);
  db.exec("DELETE FROM example");
  writeFileSync(join(dir, "04-collision.md"), "Another example.");
  assert.throws(
    () => insertExamples(seed, "text", dir),
    /04-result\.md: UNIQUE constraint failed/,
  );
});
