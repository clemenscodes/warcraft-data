use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Description {
    content: keybind_core_text::description::Description,
}

impl Layer for Description {
    type Layer = ApplicationLayer;
}

impl From<&str> for Description {
    fn from(text: &str) -> Self {
        let content = keybind_core_text::description::Description::from(text);
        Self { content }
    }
}

impl Description {
    pub fn text(&self) -> &str {
        self.content.text()
    }

    pub(crate) fn content(&self) -> &keybind_core_text::description::Description {
        &self.content
    }
}

impl fmt::Display for Description {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.content)
    }
}
