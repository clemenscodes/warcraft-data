pub mod catalog;
mod collection;
pub mod default_text;
pub mod gallery;
pub mod generator;
mod preview;

pub use collection::Templates;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
pub use preview::TemplatePreview;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Template {
    name: Arc<str>,
    description: Arc<str>,
    text: Arc<str>,
}

impl Layer for Template {
    type Layer = ApplicationLayer;
}

impl From<(&str, &str, &str)> for Template {
    fn from((name, description, text): (&str, &str, &str)) -> Self {
        Self {
            name: Arc::from(name),
            description: Arc::from(description),
            text: Arc::from(text),
        }
    }
}

impl Template {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn text(&self) -> &str {
        &self.text
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) mod fixture {
        use super::*;

        pub(crate) fn template_factory(text: &str) -> Template {
            Template::from(("Default", "The hotkeys of the game", text))
        }
    }

    #[test]
    fn a_template_has_a_name_a_description_and_a_text() {
        let text = "[AHhb]\nHotkey=T\n";

        let template = fixture::template_factory(text);

        assert_eq!(template.name(), "Default");
        assert_eq!(template.description(), "The hotkeys of the game");
        assert_eq!(template.text(), text);
    }
}
