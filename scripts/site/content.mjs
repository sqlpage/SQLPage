import { readdirSync, readFileSync } from "node:fs";
import { basename, join } from "node:path";
import { parse } from "yaml";

export function atFile(path, visit) {
  try {
    return visit(readFileSync(path, "utf8"));
  } catch (error) {
    throw new Error(`${path}: ${error.message}`, { cause: error });
  }
}

export function pages(dir, visit, yamlOptions = {}) {
  for (const file of readdirSync(dir)
    .filter((f) => f.endsWith(".md"))
    .sort()) {
    atFile(join(dir, file), (source) => {
      const text = source.replaceAll("\r\n", "\n");
      let metadata = new Map();
      let body = text;
      if (text.startsWith("---\n")) {
        const rest = text.slice(4);
        const end = /^---[ \t]*$/m.exec(rest);
        if (!end) throw new Error("Unclosed YAML front matter");
        metadata =
          parse(rest.slice(0, end.index), { mapAsMap: true, ...yamlOptions }) ??
          metadata;
        body = rest.slice(end.index + end[0].length);
      }
      visit(basename(file, ".md"), metadata, body.trim());
    });
  }
}

export function fields(map, allowed) {
  if (!(map instanceof Map)) throw new Error("Expected a YAML mapping");
  for (const key of map.keys()) {
    if (!allowed.includes(key)) throw new Error(`Unknown field: ${key}`);
  }
  return Object.fromEntries(map);
}

export function collection(dir, file, visit) {
  atFile(join(dir, file), (source) => {
    const items = parse(source, { mapAsMap: true });
    if (!Array.isArray(items)) throw new Error("Expected a YAML list");
    for (const item of items) visit(item);
  });
}

export function text(value, name) {
  if (typeof value !== "string" || !value.trim())
    throw new Error(`Expected text in ${name}`);
  return value;
}

export function parameter(meta) {
  const {
    name,
    type,
    description,
    required = false,
  } = fields(meta, ["name", "type", "description", "required"]);
  if (typeof required !== "boolean")
    throw new Error(`Expected a boolean for ${name}.required`);
  return {
    name: text(name, "name"),
    type: text(type, "type"),
    description: text(description, "description"),
    optional: required ? 0 : 1,
  };
}
