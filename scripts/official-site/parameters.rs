use anyhow::{Context, Result, bail, ensure};
use handlebars::{
    Path, PathSeg, Template,
    template::{Parameter, TemplateElement as Element},
};
use markdown::{ParseOptions, mdast::Node};
use std::collections::BTreeSet;

pub(super) struct Document {
    pub(super) overview: String,
    pub(super) summary: String,
    pub(super) fields: Vec<Field>,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum Scope {
    Top,
    Row,
    Nested,
}

pub(super) struct Field {
    pub(super) scope: Scope,
    pub(super) name: String,
    pub(super) kind: String,
    pub(super) optional: bool,
    pub(super) description: String,
}

pub(super) fn template(component: &str, source: &str, verify: bool) -> Result<Document> {
    let template = Template::compile_with_name(source, component.to_owned())?;
    let Some(Element::Comment(markdown)) = template.elements.first() else {
        bail!("Expected a leading documentation comment");
    };
    let doc = document(markdown)?;
    if verify {
        verify_reads(component, &template, &doc.fields)?;
    }
    Ok(doc)
}

pub(super) fn document(markdown: &str) -> Result<Document> {
    let tree =
        markdown::to_mdast(markdown, &ParseOptions::gfm()).expect("GFM has no syntax errors");
    let nodes = tree.children().expect("Markdown parses to a root node");
    let mut overview_end = markdown.len();
    let mut summary = None;
    let mut scope = None;
    let mut fields = Vec::new();
    for node in nodes {
        let span = node.position().expect("parsed Markdown has positions");
        let heading = match node {
            Node::Heading(h) if h.depth == 2 => match node.to_string().as_str() {
                "Top-level parameters" => Some(Scope::Top),
                "Row-level parameters" => Some(Scope::Row),
                _ => None,
            },
            _ => None,
        };
        if heading.is_some() {
            scope = heading;
            overview_end = overview_end.min(span.start.offset);
            continue;
        }
        match (node, scope) {
            (Node::Paragraph(_), None) if summary.is_none() => summary = Some(node.to_string()),
            (Node::List(list), Some(scope)) if !list.ordered => {
                for item in &list.children {
                    fields.push(field(markdown, item, scope)?);
                }
            }
            (_, Some(_)) => bail!("Expected an unordered list under the parameter heading"),
            _ => {}
        }
    }
    let overview = markdown[..overview_end].trim_matches('\n').to_owned();
    let summary = summary
        .filter(|text| !text.trim().is_empty())
        .context("Expected an overview paragraph")?
        .replace('\n', " ");
    Ok(Document {
        overview,
        summary,
        fields,
    })
}

fn field(markdown: &str, item: &Node, scope: Scope) -> Result<Field> {
    let first = item.children().and_then(|blocks| blocks.first());
    let Some(bold @ Node::Strong(_)) = first
        .and_then(Node::children)
        .and_then(|nodes| nodes.first())
    else {
        bail!("Expected a bold parameter name at the start of the item");
    };
    let name = bold.to_string();
    ensure!(
        !name.is_empty()
            && name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-')),
        "Invalid parameter name `{name}`"
    );
    let span = bold.position().unwrap();
    // Slice the Markdown source to preserve links, escapes, nested lists and code fences.
    let rest = &markdown[span.end.offset..item.position().unwrap().end.offset];
    let (header, continuation) = rest.split_once('\n').unwrap_or((rest, ""));
    let (kind, suffix) = header
        .trim_start()
        .strip_prefix('(')
        .and_then(|s| s.split_once(')'))
        .with_context(|| format!("Expected a parenthesized type after `{name}`"))?;
    let first = if suffix.trim_end().is_empty() {
        ""
    } else {
        suffix
            .strip_prefix(':')
            .context("Expected `:` before the description")?
            .trim_start()
    };
    let indentation = " ".repeat(span.start.column - 1);
    let description = std::iter::once(first)
        .filter(|line| !line.is_empty())
        .chain(
            continuation
                .lines()
                .map(|line| line.strip_prefix(&indentation).unwrap_or(line)),
        )
        .collect::<Vec<_>>()
        .join("\n");
    let (kind, required) = kind
        .strip_suffix(", required")
        .map_or((kind, false), |kind| (kind, true));
    let description = match (name.as_str(), description.trim_end()) {
        ("id", "") => {
            "id attribute added to the container in HTML. It can be used to target this item through css or for scrolling to this item through links (use \"#id\" in link url).".into()
        }
        ("class", "") => {
            "class attribute added to the container in HTML. It can be used to apply custom styling to this item through css. Added in v0.18.0.".into()
        }
        (_, "") => bail!("Missing description for `{name}`"),
        ("html_attributes" | "_sqlpage_html_attributes", target) => {
            format!(
                "Custom HTML attributes on {target}. Use trusted values only. [Custom attributes and HTMX](/html_attributes.sql)."
            )
        }
        (_, description) => description.into(),
    };
    Ok(Field {
        scope,
        name,
        kind: kind.into(),
        optional: !required,
        description,
    })
}

type Reads<'a> = BTreeSet<(Scope, &'a str)>;

fn verify_reads(component: &str, template: &Template, fields: &[Field]) -> Result<()> {
    let mut reads = Reads::new();
    walk(&template.elements, &mut vec![Scope::Top], &mut reads, true);
    let documented: Reads<'_> = fields
        .iter()
        .map(|field| (field.scope, field.name.as_str()))
        .collect();
    // shell.target is documented separately as a sub-property of menu_item.
    if component == "shell" && documented.contains(&(Scope::Top, "target")) {
        reads.insert((Scope::Top, "target"));
    }
    let missing: Vec<_> = reads.difference(&documented).collect();
    let unused: Vec<_> = documented.difference(&reads).collect();
    ensure!(
        missing.is_empty() && unused.is_empty(),
        "Undocumented parameters: {missing:?}; unread parameters: {unused:?}"
    );
    Ok(())
}

fn walk<'a>(
    elements: &'a [Element],
    scopes: &mut Vec<Scope>,
    reads: &mut Reads<'a>,
    mut top: bool,
) {
    for element in elements {
        let (params, hash) = match element {
            Element::Expression(helper)
            | Element::HtmlExpression(helper)
            | Element::HelperBlock(helper) => {
                // The first direct each_row block is split out by SQLPage's renderer.
                let scope = match helper.name.as_name() {
                    Some("each_row") if top && helper.block => {
                        top = false;
                        Some(Scope::Row)
                    }
                    Some("each" | "with") => Some(Scope::Nested),
                    _ => None,
                };
                if !helper.block
                    && helper.params.is_empty()
                    && helper.hash.is_empty()
                    && helper.name.as_name() != Some("flush_delayed")
                {
                    read(&helper.name, scopes, reads);
                }
                if let Some(inverse) = &helper.inverse {
                    walk(&inverse.elements, scopes, reads, false);
                }
                if let Some(body) = &helper.template {
                    scopes.extend(scope);
                    walk(&body.elements, scopes, reads, false);
                    if scope.is_some() {
                        scopes.pop();
                    }
                }
                (&helper.params, &helper.hash)
            }
            Element::DecoratorExpression(partial)
            | Element::DecoratorBlock(partial)
            | Element::PartialExpression(partial)
            | Element::PartialBlock(partial) => {
                // Shell's inline partial uses its declaration's scope at both calls.
                if let Some(body) = &partial.template {
                    walk(&body.elements, scopes, reads, false);
                }
                (&partial.params, &partial.hash)
            }
            _ => continue,
        };
        for parameter in params.iter().chain(hash.values()) {
            read(parameter, scopes, reads);
        }
    }
}

fn read<'a>(parameter: &'a Parameter, scopes: &[Scope], reads: &mut Reads<'a>) {
    match parameter {
        Parameter::Path(Path::Relative((segments, path))) => {
            // The path AST exposes names but keeps relative-hop rules private.
            let hops = path.split('/').take_while(|part| *part == "..").count();
            let depth = if path.starts_with("@root") {
                0
            } else {
                scopes.len().saturating_sub(hops + 1)
            };
            let scope = scopes[depth];
            if scope != Scope::Nested
                && let Some(name) = segments.iter().find_map(|segment| match segment {
                    PathSeg::Named(name) => Some(name.as_str()),
                    _ => None,
                })
            {
                reads.insert((scope, name));
            }
        }
        Parameter::Subexpression(sub) => {
            if let Element::Expression(helper) = sub.element.as_ref() {
                for argument in helper.params.iter().chain(helper.hash.values()) {
                    read(argument, scopes, reads);
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::{document, template};

    #[test]
    fn preserves_overview_sections_and_nested_markdown() {
        let source = "Résumé with [link](/).\n\n## Usage\n\n- Overview bullet\n\n## Top-level parameters\n\n - __id__ (TEXT)  \n - **type** (TEXT, required): First &amp; `code`.\n\n   - Nested bullet\n";
        let doc = document(source).unwrap();
        assert_eq!(
            doc.overview,
            "Résumé with [link](/).\n\n## Usage\n\n- Overview bullet"
        );
        assert_eq!(doc.summary, "Résumé with link.");
        assert!(doc.fields[0].optional && doc.fields[0].description.starts_with("id attribute"));
        assert_eq!(doc.fields[1].kind, "TEXT");
        assert!(!doc.fields[1].optional);
        assert_eq!(
            doc.fields[1].description,
            "First &amp; `code`.\n\n- Nested bullet"
        );
    }

    #[test]
    fn verifies_parent_paths_and_reports_both_mismatches() {
        let source = "{{!--\nOverview.\n\n## Top-level parameters\n\n- **title** (TEXT): Title.\n\n## Row-level parameters\n\n- **data** (JSON): Details.\n--}}{{#each_row}}{{#with data}}{{../../title}}{{nested}}{{/with}}{{/each_row}}";
        assert!(template("sample", "<div></div>", false).is_err());
        template("sample", source, true).unwrap();
        let Err(error) = template(
            "sample",
            &source.replace("../../title", "../../unknown"),
            true,
        ) else {
            panic!("expected a verification error")
        };
        assert_eq!(
            error.to_string(),
            "Undocumented parameters: [(Top, \"unknown\")]; unread parameters: [(Top, \"title\")]"
        );
    }
}
