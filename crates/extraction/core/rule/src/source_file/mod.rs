mod error;

use crate::archive_path::ArchivePath;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use error::SourceFileError;
use extraction_core_section::text::SourceText;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SourceFile {
    path: ArchivePath,
    text: SourceText,
}

impl Layer for SourceFile {
    type Layer = DomainLayer;
}

impl ValueObject for SourceFile {}

impl SourceFile {
    pub fn path(&self) -> &ArchivePath {
        &self.path
    }

    pub fn text(&self) -> &SourceText {
        &self.text
    }
}

impl TryFrom<(ArchivePath, &[u8])> for SourceFile {
    type Error = SourceFileError;

    fn try_from((path, bytes): (ArchivePath, &[u8])) -> Result<Self, Self::Error> {
        match SourceText::try_from(bytes) {
            Ok(text) => Ok(Self { path, text }),
            Err(error) => Err(SourceFileError::from((path, error))),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use alloc::string::ToString;

    pub(crate) mod fixture {
        use super::*;

        pub(crate) fn source_file_factory(path_text: &str, text: &str) -> SourceFile {
            let path = ArchivePath::from(path_text);
            let text = SourceText::from(text);
            SourceFile { path, text }
        }
    }

    #[test]
    fn a_source_file_yields_its_path_and_its_text() {
        let path = ArchivePath::from("war3.w3mod:units/unitskin.txt");
        let bytes = "[hpea]".as_bytes();

        let source_file = SourceFile::try_from((path.clone(), bytes)).unwrap();

        assert_eq!(source_file.path(), &path);
        assert_eq!(source_file.text(), &SourceText::from("[hpea]"));
    }

    #[test]
    fn a_file_that_is_no_text_is_an_error_with_its_path() {
        let path = ArchivePath::from("war3.w3mod:units/abilitydata.slk");
        let bytes: &[u8] = &[0xFF, 0xFE, 0x00, 0xFF];

        let error = SourceFile::try_from((path, bytes)).unwrap_err();

        let expectation = "the file `war3.w3mod:units/abilitydata.slk` is no text: \
                            invalid utf-8 sequence of 1 bytes from index 0";
        assert_eq!(error.to_string(), expectation);
    }
}
