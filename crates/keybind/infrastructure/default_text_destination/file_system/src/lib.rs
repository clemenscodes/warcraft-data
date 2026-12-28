mod error;

use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
pub use error::DefaultTextDestinationError;
use keybind_application::template::default_text::DefaultText;
use keybind_application::template::default_text::destination;
use std::ffi::OsString;
use std::fs;
use std::fs::File;
use std::io;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DefaultTextDestination {
    template_path: PathBuf,
}

impl Layer for DefaultTextDestination {
    type Layer = InfrastructureLayer;
}

impl Adapter for DefaultTextDestination {}

impl Port for DefaultTextDestination {}

impl DrivenPort for DefaultTextDestination {}

impl From<PathBuf> for DefaultTextDestination {
    fn from(template_path: PathBuf) -> Self {
        Self { template_path }
    }
}

impl DefaultTextDestination {
    fn try_compose_temporary_path(&self) -> Result<PathBuf, DefaultTextDestinationError> {
        let directory = self.template_path.parent();
        let template_name = self.template_path.file_name();
        directory
            .zip(template_name)
            .map(|(directory_path, file_name)| {
                let process_identifier = process::id();
                let mut temporary_name = OsString::from(".");
                temporary_name.push(file_name);
                temporary_name.push(format!(".{process_identifier}.tmp"));
                directory_path.join(temporary_name)
            })
            .ok_or_else(|| DefaultTextDestinationError::FileName {
                path: self.template_path.clone(),
            })
    }

    fn try_write_file(mut temporary_file: File, text: &str) -> io::Result<()> {
        temporary_file
            .write_all(text.as_bytes())
            .and_then(|()| temporary_file.sync_all())
    }

    fn try_remove_temporary_file(
        temporary_path: &Path,
        file_error: DefaultTextDestinationError,
    ) -> Result<(), DefaultTextDestinationError> {
        match fs::remove_file(temporary_path) {
            Ok(()) => Err(file_error),
            Err(error) => Err(DefaultTextDestinationError::Removal {
                path: temporary_path.to_path_buf(),
                error,
                file_error: Box::new(file_error),
            }),
        }
    }
}

impl destination::DefaultTextDestination for DefaultTextDestination {
    type DefaultTextDestinationError = DefaultTextDestinationError;

    fn try_write_text(
        &self,
        default_text: &DefaultText,
    ) -> Result<(), Self::DefaultTextDestinationError> {
        let temporary_path = self.try_compose_temporary_path()?;
        let temporary_file = File::create(&temporary_path).map_err(|error| {
            DefaultTextDestinationError::from((temporary_path.as_path(), error))
        })?;
        Self::try_write_file(temporary_file, default_text.text())
            .map_err(|error| DefaultTextDestinationError::from((temporary_path.as_path(), error)))
            .and_then(|()| {
                fs::rename(&temporary_path, &self.template_path).map_err(|error| {
                    DefaultTextDestinationError::from((self.template_path.as_path(), error))
                })
            })
            .or_else(|file_error| Self::try_remove_temporary_file(&temporary_path, file_error))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use destination::DefaultTextDestination as _;
    use std::os::unix::fs::symlink;

    mod fixture {
        use super::*;
        use keybind_application::catalog::tests::fixture::catalog_factory;
        use std::env;
        use std::io::ErrorKind;

        pub(super) fn default_text_factory() -> DefaultText {
            DefaultText::from(&catalog_factory())
        }

        pub(super) fn directory_factory(directory: &str) -> PathBuf {
            let directory_path = env::temp_dir()
                .join("keybind_infrastructure_default_text_destination_file_system")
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
    fn a_template_replaces_the_file_and_leaves_no_temporary_file() {
        let directory_path = fixture::directory_factory("replacement");
        let template_path = directory_path.join("default.txt");
        fs::write(&template_path, "a template of an earlier version").unwrap();
        let destination = DefaultTextDestination::from(template_path.clone());
        let default_text = fixture::default_text_factory();

        destination.try_write_text(&default_text).unwrap();

        let text = fs::read_to_string(&template_path).unwrap();
        assert_eq!(text, default_text.text());
        assert_eq!(fs::read_dir(&directory_path).unwrap().count(), 1);
    }

    #[test]
    fn a_full_disk_is_an_error_and_preserves_the_template() {
        let directory_path = fixture::directory_factory("full_disk");
        let template_path = directory_path.join("default.txt");
        fs::write(&template_path, "a template of an earlier version").unwrap();
        let destination = DefaultTextDestination::from(template_path.clone());
        let temporary_path = destination.try_compose_temporary_path().unwrap();
        symlink("/dev/full", &temporary_path).unwrap();
        let default_text = fixture::default_text_factory();

        let error = destination.try_write_text(&default_text).unwrap_err();

        let text = fs::read_to_string(&template_path).unwrap();
        assert!(matches!(error, DefaultTextDestinationError::File { .. }));
        assert_eq!(text, "a template of an earlier version");
        assert_eq!(fs::read_dir(&directory_path).unwrap().count(), 1);
    }

    #[test]
    fn a_path_without_a_file_a_missing_directory_and_an_occupied_path_are_errors() {
        let directory_path = fixture::directory_factory("path");
        let directory_with_content = directory_path.join("occupied");
        fs::create_dir_all(directory_with_content.join("content")).unwrap();
        let file_path = directory_path.join("missing/default.txt");
        let default_text = fixture::default_text_factory();

        let errors = [PathBuf::from("/"), file_path, directory_with_content].map(|template_path| {
            DefaultTextDestination::from(template_path)
                .try_write_text(&default_text)
                .unwrap_err()
        });

        assert!(matches!(
            errors[0],
            DefaultTextDestinationError::FileName { .. }
        ));
        assert!(matches!(
            errors[1],
            DefaultTextDestinationError::File { .. }
        ));
        assert!(matches!(
            errors[2],
            DefaultTextDestinationError::File { .. }
        ));
        assert_eq!(fs::read_dir(&directory_path).unwrap().count(), 1);
    }

    #[test]
    fn a_temporary_file_that_remains_is_an_error_with_the_first_error() {
        let directory_path = fixture::directory_factory("removal");
        let file_error = DefaultTextDestinationError::FileName {
            path: PathBuf::from("/"),
        };

        let outcome = DefaultTextDestination::try_remove_temporary_file(
            &directory_path,
            file_error,
        );

        let error = outcome.unwrap_err();
        assert!(matches!(error, DefaultTextDestinationError::Removal { .. }));
    }
}
