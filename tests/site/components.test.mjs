import assert from "node:assert/strict";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import test from "node:test";
import { insertExamples } from "../../scripts/site/components.mjs";
import { Seed } from "../../scripts/site/documentation.mjs";

test("example SQL retains file and column order and large integer values", (t) => {
  const dir = mkdtempSync(join(tmpdir(), "sqlpage-examples-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  writeFileSync(
    join(dir, "02-result.md"),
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
  db.exec("CREATE TABLE example (component, description, properties)");
  const seed = new Seed(db);
  insertExamples(seed, "text", dir);
  db.exec("DELETE FROM example");
  db.exec(seed.toString());
  const rows = db.prepare(
    "SELECT description, properties FROM example ORDER BY rowid",
  );
  rows.setReturnArrays(true);
  assert.deepEqual(rows.all(), [
    ["Just a note.", null],
    [
      "Result",
      `[{"component":"text","contents":"Reader's choice","2":9007199254740993,"1":42}]`,
    ],
  ]);
});
