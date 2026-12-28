use crate::relative_path::RelativePathError;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum FileDestinationError {
    Path {
        error: RelativePathError,
    },
    SymbolicLink {
        path: PathBuf,
        target: PathBuf,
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

impl Layer for FileDestinationError {
    type Layer = InfrastructureLayer;
}

impl From<RelativePathError> for FileDestinationError {
    fn from(error: RelativePathError) -> Self {
        Self::Path { error }
    }
}

impl From<(&Path, io::Error)> for FileDestinationError {
    fn from((path, error): (&Path, io::Error)) -> Self {
        let path = path.to_path_buf();
        Self::File { path, error }
    }
}

impl fmt::Display for FileDestinationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Path { error } => write!(formatter, "{error}"),
            Self::SymbolicLink { path, target } => write!(
                formatter,
                "the symbolic link {} leads out of the directory to {}",
                path.display(),
                target.display()
            ),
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

impl core::error::Error for FileDestinationError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Path { error } => Some(error),
            Self::SymbolicLink { .. } => None,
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
        let path = Path::new("a.slk");
        let relative_path_error = RelativePathError::AbsolutePath {
            path: path.to_path_buf(),
        };
        let file_error = FileDestinationError::from((path, io::Error::from(ErrorKind::NotFound)));
        let errors = [
            FileDestinationError::from(relative_path_error),
            FileDestinationError::SymbolicLink {
                path: path.to_path_buf(),
                target: PathBuf::from("/etc"),
            },
            FileDestinationError::from((path, io::Error::from(ErrorKind::NotFound))),
            FileDestinationError::Removal {
                path: path.to_path_buf(),
                error: io::Error::from(ErrorKind::PermissionDenied),
                file_error: Box::new(file_error),
            },
        ];

        let texts = errors.each_ref().map(FileDestinationError::to_string);

        let expectation = [
            r#"the path "a.slk" is absolute"#,
            "the symbolic link a.slk leads out of the directory to /etc",
            "a.slk: entity not found",
            "a.slk: entity not found, and the temporary file a.slk remains: permission denied",
        ];
        assert_eq!(texts, expectation);
        let source_flags = errors.each_ref().map(|error| error.source().is_some());
        assert_eq!(source_flags, [true, false, true, true]);
    }
}
