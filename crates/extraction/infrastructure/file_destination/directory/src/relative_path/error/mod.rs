use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fmt;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RelativePathError {
    Encoding { path: PathBuf },
    AbsolutePath { path: PathBuf },
    ParentDirectory { path: PathBuf },
    DrivePrefix { path: PathBuf },
    FileName { path: PathBuf },
}

impl Layer for RelativePathError {
    type Layer = InfrastructureLayer;
}

impl fmt::Display for RelativePathError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (path, description) = match self {
            Self::Encoding { path } => (path, "is not UTF-8"),
            Self::AbsolutePath { path } => (path, "is absolute"),
            Self::ParentDirectory { path } => (path, "contains the segment `..`"),
            Self::DrivePrefix { path } => (path, "contains the prefix of a drive"),
            Self::FileName { path } => (path, "names no file"),
        };
        write!(formatter, "the path {path:?} {description}")
    }
}

impl core::error::Error for RelativePathError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_states_the_path_and_what_is_wrong() {
        let path = PathBuf::from("a");
        let errors = [
            RelativePathError::Encoding { path: path.clone() },
            RelativePathError::AbsolutePath { path: path.clone() },
            RelativePathError::ParentDirectory { path: path.clone() },
            RelativePathError::DrivePrefix { path: path.clone() },
            RelativePathError::FileName { path },
        ];

        let texts = errors.map(|error| error.to_string());

        let expectation = [
            r#"the path "a" is not UTF-8"#,
            r#"the path "a" is absolute"#,
            r#"the path "a" contains the segment `..`"#,
            r#"the path "a" contains the prefix of a drive"#,
            r#"the path "a" names no file"#,
        ];
        assert_eq!(texts, expectation);
    }
}
