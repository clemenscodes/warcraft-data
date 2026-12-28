use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct GridLayoutError {
    content: keybind_core_layout::GridLayoutError,
}

impl Layer for GridLayoutError {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_layout::GridLayoutError> for GridLayoutError {
    fn from(content: keybind_core_layout::GridLayoutError) -> Self {
        Self { content }
    }
}

impl fmt::Display for GridLayoutError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.content)
    }
}

impl std::error::Error for GridLayoutError {}
