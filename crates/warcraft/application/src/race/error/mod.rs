use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct RaceError {
    error: warcraft_core_race::RaceError,
}

impl Layer for RaceError {
    type Layer = ApplicationLayer;
}

impl From<warcraft_core_race::RaceError> for RaceError {
    fn from(error: warcraft_core_race::RaceError) -> Self {
        Self { error }
    }
}

impl fmt::Display for RaceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.error, formatter)
    }
}

impl core::error::Error for RaceError {}
