mod error;

use casclib::{CascError, FileEntry, Storage};
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use extraction_application::archive;
use extraction_application::archive::paths::ArchivePaths;
use extraction_application::archive::paths::path::ArchivePath;
use extraction_application::content::FileContent;
use std::path::Path;

pub use error::ArchiveError;

const ABSENT_CONTENT_CODE: &str = "code = 1007";

#[derive(Debug)]
pub struct Archive {
    storage: Storage,
}

impl Layer for Archive {
    type Layer = InfrastructureLayer;
}

impl Adapter for Archive {}

impl Port for Archive {}

impl DrivenPort for Archive {}

impl TryFrom<&Path> for Archive {
    type Error = ArchiveError;

    fn try_from(directory: &Path) -> Result<Self, Self::Error> {
        casclib::open(directory)
            .map(|storage| Self { storage })
            .map_err(ArchiveError::from)
    }
}

impl archive::Archive for Archive {
    type ArchiveError = ArchiveError;

    fn try_list_paths(&self) -> Result<ArchivePaths, Self::ArchiveError> {
        self.storage
            .files::<String>()
            .into_iter()
            .map(|entry| entry.map(|entry| ArchivePath::from(String::from(entry.get_name()))))
            .collect::<Result<ArchivePaths, CascError>>()
            .map_err(ArchiveError::from)
    }

    fn try_read_file(&self, archive_path: &ArchivePath) -> Result<FileContent, Self::ArchiveError> {
        let entry = self.storage.entry(archive_path.text());
        FileEntry::open(entry)
            .and_then(|file| {
                let mut bytes = Vec::new();
                match file.extract(&mut bytes) {
                    Ok(_) => Ok(FileContent::from(bytes)),
                    Err(CascError::Io(error))
                        if error.to_string().contains(ABSENT_CONTENT_CODE) => {
                        Ok(FileContent::from(bytes))
                    }
                    Err(error) => Err(error),
                }
            })
            .map_err(ArchiveError::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use extraction_application::archive::Archive as _;

    mod fixture {
        use super::*;

        const STORAGE_DIRECTORY: &str = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/assets/fixtures/storage"
        );

        pub(super) fn archive_factory() -> Archive {
            Archive::try_from(Path::new(STORAGE_DIRECTORY)).unwrap()
        }
    }

    mod helper {
        use super::*;

        pub(super) fn read_file(text: &str) -> Result<FileContent, ArchiveError> {
            let archive_path = ArchivePath::from(String::from(text));
            fixture::archive_factory().try_read_file(&archive_path)
        }
    }

    #[test]
    fn a_storage_lists_the_path_of_every_file() {
        let archive = fixture::archive_factory();

        let archive_paths = archive.try_list_paths().unwrap();

        let mut texts: Vec<String> = archive_paths
            .into_iter()
            .map(|archive_path| archive_path.to_string())
            .filter(|text| text.contains('/'))
            .collect();
        texts.sort();
        let expectation = [
            "scripts/common.j",
            "sound/absent.flac",
            "textures/damaged.dds",
            "units/unitdata.slk",
        ];
        assert_eq!(texts, expectation);
    }

    #[test]
    fn a_storage_yields_the_content_of_a_file() {
        let text = "units/unitdata.slk";

        let content = helper::read_file(text).unwrap();

        assert_eq!(content.bytes(), b"ID;PWXL;N;E");
    }

    #[test]
    fn a_file_whose_content_was_never_downloaded_is_empty() {
        let text = "sound/absent.flac";

        let content = helper::read_file(text).unwrap();

        assert_eq!(content.bytes(), b"");
    }

    #[test]
    fn a_damaged_file_is_an_error() {
        let text = "textures/damaged.dds";

        let error = helper::read_file(text).unwrap_err();

        assert_eq!(
            error.to_string(),
            "CascReadFile error: code = 1000, bytes_write_total = 0"
        );
    }

    #[test]
    fn an_unknown_path_is_an_error() {
        let text = "units/absent.slk";

        let error = helper::read_file(text).unwrap_err();

        assert_eq!(error.to_string(), "File not found");
    }

    #[test]
    fn a_directory_without_a_storage_is_an_error() {
        let directory = Path::new("/dev/null");

        let error = Archive::try_from(directory).unwrap_err();

        assert_eq!(error.to_string(), "File not found");
    }
}
