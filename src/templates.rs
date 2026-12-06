use crate::app_config::AppConfig;
use crate::file_cache::AsyncFromStrWithState;
use crate::filesystem::FileAccess;
use crate::template_helpers::register_all_helpers;
use crate::{AppState, FileCache, TEMPLATES_DIR};
use async_trait::async_trait;
use handlebars::{Handlebars, RenderError, Template, template::TemplateElement};
use include_dir::{Dir, include_dir};
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub struct SplitTemplate {
    pub before_list: Template,
    pub list_content: Template,
    pub after_list: Template,
}

impl SplitTemplate {
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.before_list.name.as_deref()
    }
}

pub(crate) struct SourcedTemplate {
    pub(crate) parts: Arc<SplitTemplate>,
    source: Option<TemplateSource>,
}

impl SourcedTemplate {
    fn compile(source: &str, path: &Path, template_name: String) -> anyhow::Result<Self> {
        let parts = compile_template(source, path, template_name)?;
        Ok(Self {
            parts: Arc::new(parts),
            source: Some(TemplateSource {
                path: path.to_owned(),
                text: Arc::from(source),
            }),
        })
    }

    #[cfg(test)]
    pub(crate) fn from_split(parts: SplitTemplate) -> Self {
        Self {
            parts: Arc::new(parts),
            source: None,
        }
    }

    pub(crate) fn render_error(&self, error: RenderError) -> anyhow::Error {
        let Some(source) = &self.source else {
            return error.into();
        };
        // Inline blocks inherit a phase name from this split template. A
        // separately registered partial can supply a different name and
        // coordinates into its own template, which we do not have here.
        let from_this_template = error.template_name.as_ref().is_some_and(|name| {
            [
                &self.parts.before_list,
                &self.parts.list_content,
                &self.parts.after_list,
            ]
            .iter()
            .any(|phase| phase.name.as_ref() == Some(name))
        });
        if !from_this_template {
            return error.into();
        }
        let failure = TemplateFailure {
            path: source.path.clone(),
            source: Arc::clone(&source.text),
            position: error.line_no.zip(error.column_no),
            message: error.reason().to_string(),
        };
        anyhow::Error::new(error).context(failure)
    }
}

struct TemplateSource {
    path: PathBuf,
    text: Arc<str>,
}

#[derive(Debug)]
pub(crate) struct TemplateFailure {
    pub(crate) path: PathBuf,
    pub(crate) source: Arc<str>,
    pub(crate) position: Option<(usize, usize)>,
    pub(crate) message: String,
}

impl std::fmt::Display for TemplateFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.path.display().fmt(f)?;
        if let Some((line, column)) = self.position {
            write!(f, " (Line {line}, column {column})")?;
        }
        Ok(())
    }
}

fn compile_template(source: &str, path: &Path, name: String) -> anyhow::Result<SplitTemplate> {
    let template = Template::compile_with_name(source, name).map_err(|error| {
        let failure = TemplateFailure {
            path: path.to_owned(),
            source: Arc::from(source),
            position: error.pos(),
            message: error.reason().to_string(),
        };
        anyhow::Error::new(error).context(failure)
    })?;
    Ok(split_template(template))
}

pub fn split_template(mut original: Template) -> SplitTemplate {
    let mut elements_after = Vec::new();
    let mut mapping_after = Vec::new();
    let mut items_template = None;
    let found = original.elements.iter().position(is_template_list_item);
    if let Some(idx) = found {
        elements_after = original.elements.split_off(idx + 1);
        mapping_after = original.mapping.split_off(idx + 1);
        if let Some(TemplateElement::HelperBlock(tpl)) = original.elements.pop() {
            original.mapping.pop();
            items_template = tpl.template;
        }
    }
    let mut before_list = original.clone();
    let mut list_content = items_template.unwrap_or_default();
    let mut after_list = Template::new();
    let original_name = original.name.unwrap_or_default();
    before_list.name = Some(format!("{original_name} before each block"));
    list_content.name = Some(format!("{original_name} each block"));
    after_list.name = Some(format!("{original_name} after each block"));
    after_list.elements = elements_after;
    after_list.mapping = mapping_after;
    // Each part renders in a fresh render context, which is where handlebars
    // registers inline partials, so every part has to define them again.
    prepend_inline_partials(&before_list, &mut list_content);
    prepend_inline_partials(&before_list, &mut after_list);
    SplitTemplate {
        before_list,
        list_content,
        after_list,
    }
}

#[async_trait(? Send)]
impl AsyncFromStrWithState for SplitTemplate {
    async fn from_str_with_state(
        _app_state: &AppState,
        source: &str,
        source_path: &Path,
    ) -> anyhow::Result<Self> {
        log::debug!("Compiling template \"{}\"", source_path.display());
        compile_template(source, source_path, source_path.display().to_string())
    }
}

#[async_trait(? Send)]
impl AsyncFromStrWithState for SourcedTemplate {
    async fn from_str_with_state(
        _app_state: &AppState,
        source: &str,
        source_path: &Path,
    ) -> anyhow::Result<Self> {
        log::debug!("Compiling template \"{}\"", source_path.display());
        Self::compile(source, source_path, source_path.display().to_string())
    }
}

fn prepend_inline_partials(defining: &Template, using: &mut Template) {
    let (elements, mapping): (Vec<_>, Vec<_>) = defining
        .elements
        .iter()
        .zip(&defining.mapping)
        .filter(|(element, _)| is_inline_partial(element))
        .map(|(element, position)| (element.clone(), position.clone()))
        .unzip();
    using.elements.splice(0..0, elements);
    using.mapping.splice(0..0, mapping);
}

fn is_inline_partial(element: &TemplateElement) -> bool {
    use handlebars::template::Parameter::Name;
    matches!(element,
                    TemplateElement::DecoratorBlock(decorator)
                        if matches!(&decorator.name, Name(name) if name == "inline"))
}

fn is_template_list_item(element: &TemplateElement) -> bool {
    use Parameter::Name;
    use handlebars::template::Parameter;
    matches!(element,
                    TemplateElement::HelperBlock(tpl)
                        if matches!(&tpl.name, Name(name) if name == "each_row"))
}

#[allow(clippy::module_name_repetitions)]
pub struct AllTemplates {
    pub handlebars: Handlebars<'static>,
    split_templates: FileCache<SourcedTemplate>,
}

const STATIC_TEMPLATES: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/sqlpage/templates");

impl AllTemplates {
    pub fn init(config: &AppConfig) -> anyhow::Result<Self> {
        let mut handlebars = Handlebars::new();
        register_all_helpers(&mut handlebars, config);
        let mut this = Self {
            handlebars,
            split_templates: FileCache::new(),
        };
        this.preregister_static_templates()?;
        Ok(this)
    }

    /// Embeds pre-defined templates directly in the binary in release mode
    pub fn preregister_static_templates(&mut self) -> anyhow::Result<()> {
        for file in STATIC_TEMPLATES.files() {
            let mut path = PathBuf::from(TEMPLATES_DIR);
            path.push(file.path());
            let name = file
                .path()
                .file_stem()
                .unwrap()
                .to_string_lossy()
                .to_string();
            let source = String::from_utf8_lossy(file.contents());
            let split_template = SourcedTemplate::compile(&source, &path, name)?;
            self.split_templates.add_static(path, split_template);
        }
        Ok(())
    }

    fn template_path(name: &str) -> PathBuf {
        let mut path: PathBuf =
            PathBuf::with_capacity(TEMPLATES_DIR.len() + 1 + name.len() + ".handlebars".len());
        path.push(TEMPLATES_DIR);
        path.push(name);
        path.set_extension("handlebars");
        path
    }

    pub async fn get_template(
        &self,
        app_state: &AppState,
        name: &str,
    ) -> anyhow::Result<Arc<SplitTemplate>> {
        Ok(Arc::clone(
            &self.get_sourced_template(app_state, name).await?.parts,
        ))
    }

    pub(crate) async fn get_sourced_template(
        &self,
        app_state: &AppState,
        name: &str,
    ) -> anyhow::Result<Arc<SourcedTemplate>> {
        use anyhow::Context;
        let path = Self::template_path(name);
        self.split_templates
            .get(app_state, FileAccess::privileged(&path))
            .await
            .with_context(|| format!("Unable to get the component '{name}'"))
    }

    pub fn get_static_template(&self, name: &str) -> anyhow::Result<Arc<SplitTemplate>> {
        Ok(Arc::clone(&self.get_sourced_static_template(name)?.parts))
    }

    pub(crate) fn get_sourced_static_template(
        &self,
        name: &str,
    ) -> anyhow::Result<Arc<SourcedTemplate>> {
        let path = Self::template_path(name);
        self.split_templates.get_static(&path)
    }
}
#[test]
fn test_split_template() {
    let template = Template::compile(
        "Hello {{name}} ! \
        {{#each_row}}<li>{{this}}</li>{{/each_row}}\
        end",
    )
    .unwrap();
    let split = split_template(template);
    assert_eq!(
        split.before_list.elements,
        Template::compile("Hello {{name}} ! ").unwrap().elements
    );
    assert_eq!(
        split.list_content.elements,
        Template::compile("<li>{{this}}</li>").unwrap().elements
    );
    assert_eq!(
        split.after_list.elements,
        Template::compile("end").unwrap().elements
    );
}
