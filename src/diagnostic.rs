//! Human-readable context that can be used as an error or attached with anyhow's
//! `context`. Native errors remain in the cause chain.

use serde::Serialize;
use std::fmt;

#[derive(Debug, Clone, Serialize)]
pub(crate) struct Diagnostic {
    pub title: String,
    pub hint: Option<String>,
    pub help: Option<HelpLink>,
    pub details: Vec<Detail>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct HelpLink {
    label: &'static str,
    url: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct Detail {
    label: &'static str,
    text: String,
}

impl Diagnostic {
    pub(crate) fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            hint: None,
            help: None,
            details: Vec::new(),
        }
    }

    /// Keep a library's formatting in details when it supplies only text.
    pub(crate) fn from_text(message: &str, detail_label: &'static str) -> Self {
        let message = message.trim_end();
        if let Some((title, detail)) = message.split_once('\n') {
            Self::new(title.trim()).detail(detail_label, detail)
        } else {
            Self::new(message.trim())
        }
    }

    pub(crate) fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub(crate) fn help(mut self, label: &'static str, url: &'static str) -> Self {
        self.help = Some(HelpLink { label, url });
        self
    }

    pub(crate) fn detail(mut self, label: &'static str, text: impl Into<String>) -> Self {
        self.details.push(Detail {
            label,
            text: text.into(),
        });
        self
    }

    pub(crate) fn write_advice(&self, out: &mut impl fmt::Write) -> fmt::Result {
        if let Some(hint) = &self.hint {
            write!(out, "\n{hint}")?;
        }
        if let Some(help) = &self.help {
            write!(out, "\n{}: {}", help.label, help.url)?;
        }
        Ok(())
    }

    pub(crate) fn write_details(&self, out: &mut impl fmt::Write) -> fmt::Result {
        for detail in &self.details {
            write!(out, "\n\n{}\n{}", detail.label, detail.text)?;
        }
        Ok(())
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.title)?;
        self.write_advice(f)?;
        self.write_details(f)
    }
}

impl std::error::Error for Diagnostic {}
