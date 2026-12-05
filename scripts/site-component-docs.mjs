import { mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, parse } from "node:path";

// These HTML attributes have a shared description unless a component supplies its own.
const sharedDescriptions = new Map([
  [
    "id",
    'id attribute added to the container in HTML. It can be used to target this item through css or for scrolling to this item through links (use "#id" in link url).',
  ],
  [
    "class",
    "class attribute added to the container in HTML. It can be used to apply custom styling to this item through css. Added in v0.18.0.",
  ],
]);

function read(file) {
  return readFileSync(file, "utf8").replaceAll("\r\n", "\n");
}

function attributes(file, block) {
  const rows = [];
  const lines = block.split("\n");
  let topLevel;
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    if (!line.trim()) continue;
    const heading = /^## (Top|Row) level attributes$/.exec(line);
    if (heading) {
      topLevel = heading[1] === "Top";
      continue;
    }
    const item =
      /^( {0,3}- )\*\*([\w-]+)\*\* \(([A-Z]+)(, required)?\)(?:: ?(.*))?$/.exec(
        line,
      );
    if (topLevel === undefined || !item)
      throw new Error(`Invalid attribute in ${file}: ${line}`);
    const [, marker, name, type, required, firstLine] = item;
    const description = firstLine ? [firstLine] : [];
    const indent = " ".repeat(marker.length);
    while (
      i + 1 < lines.length &&
      (!lines[i + 1].trim() || lines[i + 1].startsWith(indent))
    ) {
      description.push(lines[++i].slice(indent.length));
    }
    const markdown =
      description.join("\n").trimEnd() || sharedDescriptions.get(name);
    if (!markdown) throw new Error(`Missing description for ${file}: ${name}`);
    rows.push([
      parse(file).name,
      Number(topLevel),
      name,
      type,
      Number(!required),
      markdown,
    ]);
  }
  return rows;
}

function readAttributes(source, templates) {
  const rows = [];
  for (const file of readdirSync(templates).sort()) {
    if (!file.endsWith(".handlebars")) continue;
    const template = read(join(templates, file));
    if (!template.startsWith("{{!-- @doc")) continue;
    const block = /^\{\{!-- @doc\n(.*?)\n--\}\}/s.exec(template);
    if (!block) throw new Error(`Invalid @doc block in ${file}`);
    rows.push(...attributes(file, block[1]));
  }
  const directory = join(source, "component-attributes");
  for (const file of readdirSync(directory).sort()) {
    rows.push(...attributes(file, read(join(directory, file))));
  }
  return rows;
}

function readExample(source, site, file) {
  const parts = /^([a-z][a-z0-9_]*)\.(\d{2,})\.(sql|standalone\.sql|md)$/.exec(
    file,
  );
  if (!parts) throw new Error(`Invalid example filename: ${file}`);
  const [, component, digits, extension] = parts;
  const number = Number(digits);
  if (number < 1 || !Number.isSafeInteger(number))
    throw new Error(`Invalid example number: ${file}`);
  const path = `doc-examples/${file}`;
  const text = read(join(source, path));
  if (extension === "md") {
    const heading = /^# ([^\n]+)\n\n(.+)$/s.exec(text);
    if (!heading)
      throw new Error(`Expected a Markdown heading and body in ${file}`);
    const [, title, description] = heading;
    return [component, number, title, description.trimEnd(), null, null, 0];
  }
  const example = /^\/\*\n([^\n]+)\n(.*?)\*\/\n(.+)$/s.exec(text);
  if (!example?.[3].trim())
    throw new Error(`Expected a title comment and SQL in ${file}`);
  const [, title, description, sql] = example;
  writeFileSync(join(site, path), sql);
  return [
    component,
    number,
    title,
    description.trim(),
    path,
    sql,
    Number(extension === "sql"),
  ];
}

// SQLPage applies the catalog alongside the site's hand-authored migrations.
function insert(table, rows) {
  const literal = (value) =>
    typeof value === "string"
      ? `'${value.replaceAll("'", "''")}'`
      : String(value);
  const values = rows.map((row) => `(${row.map(literal).join(", ")})`);
  return `INSERT INTO ${table} VALUES\n${values.join(",\n")};\n`;
}

export function writeComponentDocs(source, templates, site) {
  mkdirSync(join(site, "doc-examples"));
  const examples = readdirSync(join(source, "doc-examples"))
    .sort()
    .map((file) => readExample(source, site, file));
  writeFileSync(
    join(site, "sqlpage/migrations/105_component_docs.sql"),
    insert(
      "parameter(component, top_level, name, type, optional, description_md)",
      readAttributes(source, templates),
    ) +
      insert(
        "example(component, number, title, description, path, source, preview)",
        examples,
      ),
  );
}
