use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct KeyCodeError {
    content: keybind_core_key::error::KeyCodeError,
}

impl Layer for KeyCodeError {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_key::error::KeyCodeError> for KeyCodeError {
    fn from(content: keybind_core_key::error::KeyCodeError) -> Self {
        Self { content }
    }
}

impl fmt::Display for KeyCodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.content)
    }
}

impl std::error::Error for KeyCodeError {}
