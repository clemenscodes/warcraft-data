mod error;

use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
pub use error::CatalogDestinationError;
use std::ffi::OsString;
use std::fs;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process;
use warcraft_application::catalog::destination;
use warcraft_application::catalog::record::CatalogRecord;
use warcraft_infrastructure_catalog_source_json::document::CatalogDocument;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CatalogDestination {
    document_path: PathBuf,
}

impl Layer for CatalogDestination {
    type Layer = InfrastructureLayer;
}

impl Adapter for CatalogDestination {}

impl Port for CatalogDestination {}

impl DrivenPort for CatalogDestination {}

impl From<PathBuf> for CatalogDestination {
    fn from(document_path: PathBuf) -> Self {
        Self { document_path }
    }
}

impl CatalogDestination {
    fn try_compose_temporary_path(&self) -> Result<PathBuf, CatalogDestinationError> {
        let directory = self.document_path.parent();
        let document_name = self.document_path.file_name();
        directory
            .zip(document_name)
            .map(|(directory_path, file_name)| {
                let process_identifier = process::id();
                let mut temporary_name = OsString::from(".");
                temporary_name.push(file_name);
                temporary_name.push(format!(".{process_identifier}.tmp"));
                directory_path.join(temporary_name)
            })
            .ok_or_else(|| CatalogDestinationError::FileName {
                path: self.document_path.clone(),
            })
    }

    fn try_write_document(
        temporary_path: &Path,
        temporary_file: &File,
        document: &CatalogDocument<'_>,
    ) -> Result<(), CatalogDestinationError> {
        let mut writer = BufWriter::new(temporary_file);
        document
            .try_serialize_document(&mut writer)
            .map_err(|error| CatalogDestinationError::from((temporary_path, error)))?;
        writer
            .flush()
            .and_then(|()| temporary_file.sync_all())
            .map_err(|error| CatalogDestinationError::from((temporary_path, error)))
    }

    fn try_remove_temporary_file(
        temporary_path: &Path,
        file_error: CatalogDestinationError,
    ) -> Result<(), CatalogDestinationError> {
        match fs::remove_file(temporary_path) {
            Ok(()) => Err(file_error),
            Err(error) => Err(CatalogDestinationError::Removal {
                path: temporary_path.to_path_buf(),
                error,
                file_error: Box::new(file_error),
            }),
        }
    }
}

impl destination::CatalogDestination for CatalogDestination {
    type CatalogDestinationError = CatalogDestinationError;

    fn try_write_catalog(
        &self,
        record: &CatalogRecord<'_>,
    ) -> Result<(), Self::CatalogDestinationError> {
        let document = CatalogDocument::from(record.clone());
        let temporary_path = self.try_compose_temporary_path()?;
        let temporary_file = File::create(&temporary_path)
            .map_err(|error| CatalogDestinationError::from((temporary_path.as_path(), error)))?;
        Self::try_write_document(&temporary_path, &temporary_file, &document)
            .and_then(|()| {
                fs::rename(&temporary_path, &self.document_path).map_err(|error| {
                    CatalogDestinationError::from((self.document_path.as_path(), error))
                })
            })
            .or_else(|file_error| Self::try_remove_temporary_file(&temporary_path, file_error))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use destination::CatalogDestination as _;
    use std::os::unix::fs::symlink;

    mod fixture {
        use std::env;
        use std::fs;
        use std::io::ErrorKind;
        use std::path::PathBuf;
        use warcraft_application::catalog::record::CatalogRecord;
        use warcraft_application::catalog::record::hotkey::section::SectionHotkeysRecord;
        use warcraft_application::catalog::record::object::ObjectRecord;

        pub(super) fn record_factory() -> CatalogRecord<'static> {
            let object = ObjectRecord {
                identity: "hfoo",
                names: vec![String::from("Footman")],
                ..ObjectRecord::default()
            };
            let default_hotkeys = SectionHotkeysRecord {
                section: String::from("hfoo"),
                hotkey: Some(String::from("F")),
                ..SectionHotkeysRecord::default()
            };
            CatalogRecord {
                objects: vec![object],
                default_hotkeys: vec![default_hotkeys],
                ..CatalogRecord::default()
            }
        }

        pub(super) fn directory_factory(directory: &str) -> PathBuf {
            let directory_path = env::temp_dir()
                .join("warcraft_infrastructure_catalog_destination_json")
                .join(directory);
            match fs::remove_dir_all(&directory_path) {
                Ok(()) => (),
                Err(error) => assert_eq!(error.kind(), ErrorKind::NotFound),
            }
            fs::create_dir_all(&directory_path).unwrap();
            directory_path
        }
    }

    #[test]
    fn a_catalog_replaces_the_document_and_leaves_no_temporary_file() {
        let directory_path = fixture::directory_factory("replacement");
        let document_path = directory_path.join("catalog.json");
        fs::write(&document_path, "a document of an earlier version").unwrap();
        let destination = CatalogDestination::from(document_path.clone());
        let record = fixture::record_factory();

        destination.try_write_catalog(&record).unwrap();

        let text = fs::read_to_string(&document_path).unwrap();
        let document = CatalogDocument::try_from(text.as_str()).unwrap();
        assert_eq!(CatalogRecord::from(document), record);
        assert_eq!(fs::read_dir(&directory_path).unwrap().count(), 1);
    }

    #[test]
    fn a_full_disk_is_an_error_and_preserves_the_document() {
        let directory_path = fixture::directory_factory("full_disk");
        let document_path = directory_path.join("catalog.json");
        fs::write(&document_path, "a document of an earlier version").unwrap();
        let destination = CatalogDestination::from(document_path.clone());
        let temporary_path = destination.try_compose_temporary_path().unwrap();
        symlink("/dev/full", &temporary_path).unwrap();
        let record = fixture::record_factory();

        let error = destination.try_write_catalog(&record).unwrap_err();

        let text = fs::read_to_string(&document_path).unwrap();
        assert!(matches!(error, CatalogDestinationError::File { .. }));
        assert_eq!(text, "a document of an earlier version");
        assert_eq!(fs::read_dir(&directory_path).unwrap().count(), 1);
    }

    #[test]
    fn a_document_larger_than_the_space_is_an_error() {
        let directory_path = fixture::directory_factory("large_document");
        let destination = CatalogDestination::from(directory_path.join("catalog.json"));
        let temporary_path = destination.try_compose_temporary_path().unwrap();
        symlink("/dev/full", &temporary_path).unwrap();
        let record = fixture::record_factory();
        let hotkeys = vec![record.default_hotkeys[0].clone(); 1000];
        let document_record = CatalogRecord {
            default_hotkeys: hotkeys,
            ..record
        };

        let error = destination.try_write_catalog(&document_record).unwrap_err();

        assert!(matches!(error, CatalogDestinationError::Document { .. }));
    }

    #[test]
    fn a_path_without_a_file_a_missing_directory_and_an_occupied_path_are_errors() {
        let directory_path = fixture::directory_factory("path");
        let content_path = directory_path.join("occupied");
        fs::create_dir_all(content_path.join("content")).unwrap();
        let file_path = directory_path.join("missing/catalog.json");
        let record = fixture::record_factory();

        let errors = [PathBuf::from("/"), file_path, content_path].map(|document_path| {
            CatalogDestination::from(document_path)
                .try_write_catalog(&record)
                .unwrap_err()
        });

        assert!(matches!(
            errors[0],
            CatalogDestinationError::FileName { .. }
        ));
        assert!(matches!(errors[1], CatalogDestinationError::File { .. }));
        assert!(matches!(errors[2], CatalogDestinationError::File { .. }));
        assert_eq!(fs::read_dir(&directory_path).unwrap().count(), 1);
    }

    #[test]
    fn a_temporary_file_that_remains_is_an_error_with_the_first_error() {
        let directory_path = fixture::directory_factory("removal");
        let file_error = CatalogDestinationError::FileName {
            path: PathBuf::from("/"),
        };

        let outcome = CatalogDestination::try_remove_temporary_file(&directory_path, file_error);

        let error = outcome.unwrap_err();
        assert!(matches!(error, CatalogDestinationError::Removal { .. }));
    }
}
