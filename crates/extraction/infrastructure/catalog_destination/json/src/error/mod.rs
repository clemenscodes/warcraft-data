use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use warcraft_infrastructure_catalog_source_json::DocumentError;

#[derive(Debug)]
pub enum CatalogDestinationError {
    FileName {
        path: PathBuf,
    },
    Document {
        path: PathBuf,
        error: DocumentError,
    },
    File {
        path: PathBuf,
        error: io::Error,
    },
    Removal {
        path: PathBuf,
        error: io::Error,
        file_error: Box<Self>,
    },
}

impl Layer for CatalogDestinationError {
    type Layer = InfrastructureLayer;
}

impl From<(&Path, DocumentError)> for CatalogDestinationError {
    fn from((path, error): (&Path, DocumentError)) -> Self {
        let path = path.to_path_buf();
        Self::Document { path, error }
    }
}

impl From<(&Path, io::Error)> for CatalogDestinationError {
    fn from((path, error): (&Path, io::Error)) -> Self {
        let path = path.to_path_buf();
        Self::File { path, error }
    }
}

impl fmt::Display for CatalogDestinationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FileName { path } => {
                write!(formatter, "the path {} names no file", path.display())
            }
            Self::Document { path, error } => write!(formatter, "{}: {error}", path.display()),
            Self::File { path, error } => write!(formatter, "{}: {error}", path.display()),
            Self::Removal {
                path,
                error,
                file_error,
            } => write!(
                formatter,
                "{file_error}, and the temporary file {} remains: {error}",
                path.display()
            ),
        }
    }
}

impl core::error::Error for CatalogDestinationError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::FileName { .. } => None,
            Self::Document { error, .. } => Some(error),
            Self::File { error, .. } | Self::Removal { error, .. } => Some(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::error::Error;
    use std::io::ErrorKind;
    use warcraft_infrastructure_catalog_source_json::document::CatalogDocument;

    #[test]
    fn every_error_states_the_path_and_its_source() {
        let path = Path::new("catalog.json");
        let document_error = CatalogDocument::try_from("").unwrap_err();
        let file_error = CatalogDestinationError::from((
            path,
            io::Error::from(ErrorKind::NotFound),
        ));
        let errors = [
            CatalogDestinationError::FileName {
                path: path.to_path_buf(),
            },
            CatalogDestinationError::from((path, document_error)),
            CatalogDestinationError::from((path, io::Error::from(ErrorKind::NotFound))),
            CatalogDestinationError::Removal {
                path: path.to_path_buf(),
                error: io::Error::from(ErrorKind::PermissionDenied),
                file_error: Box::new(file_error),
            },
        ];

        let texts = errors.each_ref().map(CatalogDestinationError::to_string);

        let expectation = [
            "the path catalog.json names no file",
            "catalog.json: the document of the game data is broken: EOF while parsing a value at line 1 column 0",
            "catalog.json: entity not found",
            "catalog.json: entity not found, and the temporary file catalog.json remains: permission denied",
        ];
        assert_eq!(texts, expectation);
        let source_flags = errors.each_ref().map(|error| error.source().is_some());
        assert_eq!(source_flags, [false, true, true, true]);
    }
}
