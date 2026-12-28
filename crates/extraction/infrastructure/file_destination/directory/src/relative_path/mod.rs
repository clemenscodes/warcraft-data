mod error;

use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
pub use error::RelativePathError;
use extraction_application::file_destination::path::DestinationPath;

const SEPARATORS: [char; 2] = ['/', '\\'];

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) struct RelativePath {
    directory_names: Vec<String>,
    file_name: String,
}

impl Layer for RelativePath {
    type Layer = InfrastructureLayer;
}

impl RelativePath {
    pub(super) fn directory_names(&self) -> &[String] {
        &self.directory_names
    }

    pub(super) fn file_name(&self) -> &str {
        &self.file_name
    }

    fn has_drive_prefix(segment: &str) -> bool {
        let mut characters = segment.chars();
        let drive_letter = characters.next();
        drive_letter.is_some_and(|letter| letter.is_ascii_alphabetic())
            && characters.next() == Some(':')
    }
}

impl TryFrom<&DestinationPath> for RelativePath {
    type Error = RelativePathError;

    fn try_from(destination_path: &DestinationPath) -> Result<Self, Self::Error> {
        let path = destination_path.path().to_path_buf();
        let Some(text) = destination_path.path().to_str() else {
            return Err(RelativePathError::Encoding { path });
        };
        if text.starts_with(SEPARATORS) {
            return Err(RelativePathError::AbsolutePath { path });
        }
        let mut segments: Vec<String> = text.split(SEPARATORS).map(String::from).collect();
        segments.retain(|segment| !segment.is_empty() && segment != ".");
        if segments.iter().any(|segment| segment == "..") {
            return Err(RelativePathError::ParentDirectory { path });
        }
        if segments
            .iter()
            .any(|segment| Self::has_drive_prefix(segment))
        {
            return Err(RelativePathError::DrivePrefix { path });
        }
        match segments.pop() {
            Some(file_name) => Ok(Self {
                directory_names: segments,
                file_name,
            }),
            None => Err(RelativePathError::FileName { path }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    use std::path::PathBuf;

    mod helper {
        use super::*;

        pub(super) fn try_parse_path(text: &str) -> Result<RelativePath, RelativePathError> {
            let destination_path = DestinationPath::from(PathBuf::from(text));
            RelativePath::try_from(&destination_path)
        }
    }

    #[test]
    fn slashes_and_backslashes_separate_the_segments() {
        let texts = [
            "units/human/a.slk",
            r"units\human\a.slk",
            "./units//human/a.slk",
        ];

        let relative_paths = texts.map(|text| helper::try_parse_path(text).unwrap());

        relative_paths.iter().for_each(|relative_path| {
            assert_eq!(relative_path.directory_names(), ["units", "human"]);
            assert_eq!(relative_path.file_name(), "a.slk");
        });
    }

    #[test]
    fn dots_and_colons_inside_a_name_are_no_error() {
        let texts = ["war3.w3mod:a.slk", "..a", "a..", "...", "1:a"];

        let relative_paths = texts.map(|text| helper::try_parse_path(text).unwrap());

        let file_names = relative_paths.each_ref().map(RelativePath::file_name);
        assert_eq!(file_names, texts);
    }

    #[test]
    fn the_segment_of_a_parent_directory_is_an_error() {
        let texts = [
            "..",
            "../a",
            "units/../../a",
            "units/..",
            r"..\a",
            r"units\..\..\a",
            r"units/..\a",
        ];

        let errors = texts.map(|text| helper::try_parse_path(text).unwrap_err());

        let expectation = texts
            .map(PathBuf::from)
            .map(|path| RelativePathError::ParentDirectory { path });
        assert_eq!(errors, expectation);
    }

    #[test]
    fn an_absolute_path_is_an_error() {
        let texts = [
            "/etc/passwd",
            r"\windows\a",
            r"\\server\share\a",
            "//server/share/a",
        ];

        let errors = texts.map(|text| helper::try_parse_path(text).unwrap_err());

        let expectation = texts
            .map(PathBuf::from)
            .map(|path| RelativePathError::AbsolutePath { path });
        assert_eq!(errors, expectation);
    }

    #[test]
    fn the_prefix_of_a_drive_is_an_error() {
        let texts = [r"C:\windows\a", "c:/a", "C:a", "units/D:/a"];

        let errors = texts.map(|text| helper::try_parse_path(text).unwrap_err());

        let expectation = texts
            .map(PathBuf::from)
            .map(|path| RelativePathError::DrivePrefix { path });
        assert_eq!(errors, expectation);
    }

    #[test]
    fn a_path_without_a_file_name_is_an_error() {
        let texts = ["", ".", "./"];

        let errors = texts.map(|text| helper::try_parse_path(text).unwrap_err());

        let expectation = texts
            .map(PathBuf::from)
            .map(|path| RelativePathError::FileName { path });
        assert_eq!(errors, expectation);
    }

    #[test]
    fn a_path_that_is_no_text_is_an_error() {
        let path = PathBuf::from(OsString::from_vec(vec![0xFF]));
        let destination_path = DestinationPath::from(path.clone());

        let error = RelativePath::try_from(&destination_path).unwrap_err();

        assert_eq!(error, RelativePathError::Encoding { path });
    }
}
