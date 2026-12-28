use domain_driven_design_application::layer::{ApplicationLayer, Layer};
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Punctuation {
    content: keybind_core_key::punctuation::Punctuation,
}

impl Layer for Punctuation {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_key::punctuation::Punctuation> for Punctuation {
    fn from(content: keybind_core_key::punctuation::Punctuation) -> Self {
        Self { content }
    }
}

impl From<Punctuation> for keybind_core_key::punctuation::Punctuation {
    fn from(punctuation: Punctuation) -> Self {
        punctuation.content
    }
}
