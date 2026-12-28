use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoordinateError {
    content: keybind_core_grid::CoordinateError,
}

impl Layer for CoordinateError {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_grid::CoordinateError> for CoordinateError {
    fn from(content: keybind_core_grid::CoordinateError) -> Self {
        Self { content }
    }
}

impl fmt::Display for CoordinateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.content)
    }
}

impl std::error::Error for CoordinateError {}
