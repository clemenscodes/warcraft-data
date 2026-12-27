use crate::archive_path::ArchivePath;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use std::fmt;
use std::str::Utf8Error;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceFileError {
    path: ArchivePath,
    error: Utf8Error,
}

impl Layer for SourceFileError {
    type Layer = DomainLayer;
}

impl ValueObject for SourceFileError {}

impl From<(ArchivePath, Utf8Error)> for SourceFileError {
    fn from((path, error): (ArchivePath, Utf8Error)) -> Self {
        Self { path, error }
    }
}

impl fmt::Display for SourceFileError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { path, error } = self;
        write!(formatter, "the file `{path}` is no text: {error}")
    }
}

impl core::error::Error for SourceFileError {}
