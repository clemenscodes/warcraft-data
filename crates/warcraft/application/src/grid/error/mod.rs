use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoordinateError {
    error: warcraft_core_grid::CoordinateError,
}

impl Layer for CoordinateError {
    type Layer = ApplicationLayer;
}

impl From<warcraft_core_grid::CoordinateError> for CoordinateError {
    fn from(error: warcraft_core_grid::CoordinateError) -> Self {
        Self { error }
    }
}

impl fmt::Display for CoordinateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.error, formatter)
    }
}

impl core::error::Error for CoordinateError {}
