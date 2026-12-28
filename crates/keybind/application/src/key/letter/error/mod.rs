use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct LetterError {
    content: keybind_core_key::letter::error::LetterError,
}

impl Layer for LetterError {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_key::letter::error::LetterError> for LetterError {
    fn from(content: keybind_core_key::letter::error::LetterError) -> Self {
        Self { content }
    }
}

impl fmt::Display for LetterError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.content)
    }
}

impl std::error::Error for LetterError {}
