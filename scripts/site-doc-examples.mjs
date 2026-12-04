import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

function literal(value) {
  return typeof value === "number"
    ? String(value)
    : `'${value.replaceAll("'", "''")}'`;
}

function insert(table, columns, values) {
  return `INSERT INTO ${table} (${columns}) VALUES (${values.map(literal).join(", ")});`;
}

// Only the metadata is generated. The executable SQL files are copied verbatim.
export function writeExampleCatalog(site, templates) {
  const sql = ["-- Generated component parameters and native example index."];
  const components = new Set();

  for (const file of readdirSync(templates).sort()) {
    if (!file.endsWith(".handlebars")) continue;
    const name = file.slice(0, -".handlebars".length);
    const template = readFileSync(join(templates, file), "utf8");
    if (!template.startsWith("{{!-- @doc")) continue;
    const block = /^\{\{!-- @doc\r?\n([\s\S]*?)\r?\n--\}\}/.exec(template);
    if (!block) throw new Error(`Invalid @doc block in ${file}`);
    components.add(name);
    const seen = new Set();
    for (const line of block[1].split(/\r?\n/).filter((line) => line.trim())) {
      const field = /^(top|row) (\w+) ([A-Z]+) (required|optional): (.+)$/.exec(
        line,
      );
      if (!field) throw new Error(`Invalid @doc line in ${file}: ${line}`);
      const [, level, parameter, type, presence, description] = field;
      const key = `${level}.${parameter}`;
      if (seen.has(key))
        throw new Error(`Duplicate parameter ${key} in ${file}`);
      seen.add(key);
      sql.push(
        insert(
          "parameter",
          "component, top_level, name, type, optional, description_md",
          [
            name,
            Number(level === "top"),
            parameter,
            type,
            Number(presence === "optional"),
            description,
          ],
        ),
      );
    }
  }

  const exampleKeys = new Set();
  for (const file of readdirSync(join(site, "doc-examples")).sort()) {
    const parts = /^([a-z][a-z0-9_]*)\.([1-9]\d*|0[1-9])\.sql$/.exec(file);
    if (!parts) throw new Error(`Expected <component>.<number>.sql: ${file}`);
    const [, name, digits] = parts;
    const number = Number(digits);
    if (!Number.isSafeInteger(number))
      throw new Error(`Invalid example number: ${file}`);
    if (!components.has(name)) throw new Error(`No @doc template for ${file}`);
    const key = `${name}.${number}`;
    if (exampleKeys.has(key))
      throw new Error(`Duplicate example number: ${file}`);
    exampleKeys.add(key);
    const path = `doc-examples/${file}`;
    const source = readFileSync(join(site, path), "utf8");
    const header = /^\/\*\s*([^\r\n]+)([\s\S]*?)\*\//.exec(source);
    if (!header?.[1].trim() || !source.slice(header[0].length).trim()) {
      throw new Error(`Expected a title comment and runnable SQL: ${file}`);
    }
    sql.push(
      insert(
        "native_example",
        "component, number, title, description, path, source",
        [name, number, header[1].trim(), header[2].trim(), path, source],
      ),
    );
  }
  writeFileSync(
    join(site, "sqlpage/migrations/100_native_doc_examples.sql"),
    `${sql.join("\n")}\n`,
  );
}
