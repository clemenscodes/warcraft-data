use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_rule::source_file;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceFileError {
    error: source_file::SourceFileError,
}

impl Layer for SourceFileError {
    type Layer = ApplicationLayer;
}

impl From<source_file::SourceFileError> for SourceFileError {
    fn from(error: source_file::SourceFileError) -> Self {
        Self { error }
    }
}

impl fmt::Display for SourceFileError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.error, formatter)
    }
}

impl core::error::Error for SourceFileError {}
