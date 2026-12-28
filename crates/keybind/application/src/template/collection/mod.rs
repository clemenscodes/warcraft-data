use crate::template::Template;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::iter;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Templates {
    default_template: Template,
    alternatives: Vec<Template>,
}

impl Layer for Templates {
    type Layer = ApplicationLayer;
}

impl From<(Template, Vec<Template>)> for Templates {
    fn from((default_template, alternatives): (Template, Vec<Template>)) -> Self {
        Self {
            default_template,
            alternatives,
        }
    }
}

impl Templates {
    pub fn default_template(&self) -> &Template {
        &self.default_template
    }

    pub fn templates(&self) -> impl Iterator<Item = &Template> {
        iter::once(&self.default_template).chain(&self.alternatives)
    }
}
