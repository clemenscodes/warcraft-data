use casclib::CascError;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fmt;

#[derive(Debug)]
pub struct ArchiveError {
    error: CascError,
}

impl Layer for ArchiveError {
    type Layer = InfrastructureLayer;
}

impl From<CascError> for ArchiveError {
    fn from(error: CascError) -> Self {
        Self { error }
    }
}

impl fmt::Display for ArchiveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.error)
    }
}

impl core::error::Error for ArchiveError {}
