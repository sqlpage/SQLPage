import assert from "node:assert/strict";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import test from "node:test";
import { insertPosts, Seed } from "../../scripts/site/documentation.mjs";

test("a Markdown post survives replay as a SQLite migration", (t) => {
  const dir = mkdtempSync(join(tmpdir(), "sqlpage-posts-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const post = join(dir, "one.md");
  writeFileSync(
    post,
    "---\r\ntitle: SQLPage's news\r\ndate: '2026-11-01'\r\nicon: news\r\nsummary: An announcement\r\n---\r\nA reader's choice.\r\n",
  );
  const db = new DatabaseSync(":memory:");
  t.after(() => db.close());
  db.exec(
    "CREATE TABLE blog_posts (title PRIMARY KEY, created_at, icon, description, external_url, content)",
  );
  const seed = new Seed(db);
  insertPosts(seed, dir);
  db.exec("DELETE FROM blog_posts");
  db.exec(seed.toString());
  const { title, content } = db
    .prepare("SELECT title, content FROM blog_posts")
    .get();
  assert.equal(title, "SQLPage's news");
  assert.equal(content, "A reader's choice.");

  writeFileSync(post, "---\ntitle: Unclosed\n");
  assert.throws(
    () => insertPosts(seed, dir),
    /one\.md: Unclosed YAML front matter/,
  );
});
