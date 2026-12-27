use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum DefaultTextDestinationError {
    FileName {
        path: PathBuf,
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

impl Layer for DefaultTextDestinationError {
    type Layer = InfrastructureLayer;
}

impl From<(&Path, io::Error)> for DefaultTextDestinationError {
    fn from((path, error): (&Path, io::Error)) -> Self {
        let path = path.to_path_buf();
        Self::File { path, error }
    }
}

impl fmt::Display for DefaultTextDestinationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FileName { path } => {
                write!(formatter, "the path {} names no file", path.display())
            }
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

impl core::error::Error for DefaultTextDestinationError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::FileName { .. } => None,
            Self::File { error, .. } | Self::Removal { error, .. } => Some(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::error::Error;
    use std::io::ErrorKind;

    #[test]
    fn every_error_states_the_path_and_its_source() {
        let path = Path::new("default.txt");
        let file_error = DefaultTextDestinationError::from((
            path,
            io::Error::from(ErrorKind::NotFound),
        ));
        let errors = [
            DefaultTextDestinationError::FileName {
                path: path.to_path_buf(),
            },
            DefaultTextDestinationError::from((path, io::Error::from(ErrorKind::NotFound))),
            DefaultTextDestinationError::Removal {
                path: path.to_path_buf(),
                error: io::Error::from(ErrorKind::PermissionDenied),
                file_error: Box::new(file_error),
            },
        ];

        let texts = errors
            .each_ref()
            .map(DefaultTextDestinationError::to_string);

        let expectation = [
            "the path default.txt names no file",
            "default.txt: entity not found",
            "default.txt: entity not found, and the temporary file default.txt remains: permission denied",
        ];
        assert_eq!(texts, expectation);
        let source_flags = errors.each_ref().map(|error| error.source().is_some());
        assert_eq!(source_flags, [false, true, true]);
    }
}
