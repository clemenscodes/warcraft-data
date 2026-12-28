mod error;
mod relative_path;

use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
pub use error::FileDestinationError;
use extraction_application::content::FileContent;
use extraction_application::file_destination;
use extraction_application::file_destination::path::DestinationPath;
use relative_path::RelativePath;
pub use relative_path::RelativePathError;
use std::fs;
use std::fs::File;
use std::io;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FileDestination {
    directory_path: PathBuf,
}

impl Layer for FileDestination {
    type Layer = InfrastructureLayer;
}

impl Adapter for FileDestination {}

impl Port for FileDestination {}

impl DrivenPort for FileDestination {}

impl From<PathBuf> for FileDestination {
    fn from(directory_path: PathBuf) -> Self {
        Self { directory_path }
    }
}

impl FileDestination {
    fn try_create_directory(path: &Path) -> io::Result<PathBuf> {
        match fs::create_dir(path) {
            Ok(()) => fs::canonicalize(path),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => fs::canonicalize(path),
            Err(error) => Err(error),
        }
    }

    fn try_create_directories(
        &self,
        relative_path: &RelativePath,
    ) -> Result<PathBuf, FileDestinationError> {
        let base_directory = fs::create_dir_all(&self.directory_path)
            .and_then(|()| fs::canonicalize(&self.directory_path))
            .map_err(|error| FileDestinationError::from((self.directory_path.as_path(), error)))?;
        let mut directory_names = relative_path.directory_names().iter();
        directory_names.try_fold(base_directory.clone(), |directory, directory_name| {
            let path = directory.join(directory_name);
            match Self::try_create_directory(&path) {
                Ok(target) if target.starts_with(&base_directory) => Ok(target),
                Ok(target) => Err(FileDestinationError::SymbolicLink { path, target }),
                Err(error) => Err(FileDestinationError::from((path.as_path(), error))),
            }
        })
    }

    fn try_remove_temporary_file(
        temporary_path: &Path,
        file_error: FileDestinationError,
    ) -> Result<(), FileDestinationError> {
        match fs::remove_file(temporary_path) {
            Ok(()) => Err(file_error),
            Err(error) => Err(FileDestinationError::Removal {
                path: temporary_path.to_path_buf(),
                error,
                file_error: Box::new(file_error),
            }),
        }
    }
}

impl file_destination::FileDestination for FileDestination {
    type FileDestinationError = FileDestinationError;

    fn try_write_file(
        &self,
        destination_path: &DestinationPath,
        content: &FileContent,
    ) -> Result<(), Self::FileDestinationError> {
        let relative_path = RelativePath::try_from(destination_path)?;
        let directory = self.try_create_directories(&relative_path)?;
        let file_name = relative_path.file_name();
        let process_identifier = process::id();
        let file_path = directory.join(file_name);
        let temporary_path = directory.join(format!(".{file_name}.{process_identifier}.tmp"));
        let mut temporary_file = File::create_new(&temporary_path)
            .map_err(|error| FileDestinationError::from((temporary_path.as_path(), error)))?;
        temporary_file
            .write_all(content.bytes())
            .and_then(|()| temporary_file.sync_all())
            .and_then(|()| fs::rename(&temporary_path, &file_path))
            .map_err(|error| FileDestinationError::from((file_path.as_path(), error)))
            .or_else(|file_error| Self::try_remove_temporary_file(&temporary_path, file_error))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use file_destination::FileDestination as _;
    use std::os::unix::fs::symlink;

    mod fixture {
        use std::env;
        use std::fs;
        use std::io::ErrorKind;
        use std::path::PathBuf;

        pub(super) fn directory_factory(directory: &str) -> PathBuf {
            let directory_path = env::temp_dir()
                .join("extraction_infrastructure_file_destination_directory")
                .join(directory);
            match fs::remove_dir_all(&directory_path) {
                Ok(()) => (),
                Err(error) => assert_eq!(error.kind(), ErrorKind::NotFound),
            }
            fs::create_dir_all(&directory_path).unwrap();
            fs::canonicalize(directory_path).unwrap()
        }
    }

    mod helper {
        use super::*;

        pub(super) fn try_write_text(
            directory_path: &Path,
            path_text: &str,
        ) -> Result<(), FileDestinationError> {
            let file_destination = FileDestination::from(directory_path.to_path_buf());
            let destination_path = DestinationPath::from(PathBuf::from(path_text));
            let content = FileContent::from(b"content".to_vec());
            file_destination.try_write_file(&destination_path, &content)
        }
    }

    #[test]
    fn a_file_lands_below_new_directories_and_leaves_no_temporary_file() {
        let directory_path = fixture::directory_factory("creation").join("base");

        helper::try_write_text(&directory_path, "units/human/a.slk").unwrap();

        let file_directory = directory_path.join("units/human");
        let text = fs::read_to_string(file_directory.join("a.slk")).unwrap();
        assert_eq!(text, "content");
        assert_eq!(fs::read_dir(file_directory).unwrap().count(), 1);
    }

    #[test]
    fn a_file_that_exists_is_replaced() {
        let directory_path = fixture::directory_factory("replacement");
        let file_path = directory_path.join("a.slk");
        fs::write(&file_path, "a longer content of an earlier version").unwrap();

        helper::try_write_text(&directory_path, "a.slk").unwrap();

        assert_eq!(fs::read_to_string(file_path).unwrap(), "content");
    }

    #[test]
    fn a_path_that_leaves_the_directory_is_an_error_and_creates_nothing() {
        let directory_path = fixture::directory_factory("path");
        let base_directory = directory_path.join("base");
        let absolute_path = directory_path.join("a.slk");
        let absolute_text = absolute_path.to_str().unwrap();
        let path_texts = ["../a.slk", r"..\a.slk", absolute_text, r"C:\a.slk"];

        let errors = path_texts
            .map(|path_text| helper::try_write_text(&base_directory, path_text).unwrap_err());

        errors
            .iter()
            .for_each(|error| assert!(matches!(error, FileDestinationError::Path { .. })));
        assert_eq!(fs::read_dir(directory_path).unwrap().count(), 0);
    }

    #[test]
    fn a_symbolic_link_that_leads_out_of_the_directory_is_an_error_and_creates_nothing() {
        let directory_path = fixture::directory_factory("symbolic_link");
        let base_directory = directory_path.join("base");
        let target_directory = directory_path.join("target");
        fs::create_dir(&base_directory).unwrap();
        fs::create_dir(&target_directory).unwrap();
        symlink("../target", base_directory.join("units")).unwrap();

        let error = helper::try_write_text(&base_directory, "units/human/a.slk").unwrap_err();

        let text = error.to_string();
        let expectation = format!(
            "the symbolic link {} leads out of the directory to {}",
            base_directory.join("units").display(),
            target_directory.display()
        );
        assert_eq!(text, expectation);
        assert_eq!(fs::read_dir(target_directory).unwrap().count(), 0);
    }

    #[test]
    fn a_directory_whose_name_starts_like_the_base_is_outside_it() {
        let directory_path = fixture::directory_factory("similar_name");
        let base_directory = directory_path.join("base");
        fs::create_dir(&base_directory).unwrap();
        fs::create_dir(directory_path.join("base_target")).unwrap();
        symlink("../base_target", base_directory.join("units")).unwrap();

        let error = helper::try_write_text(&base_directory, "units/a.slk").unwrap_err();

        assert!(matches!(error, FileDestinationError::SymbolicLink { .. }));
    }

    #[test]
    fn a_symbolic_link_inside_the_directory_is_followed() {
        let directory_path = fixture::directory_factory("inner_link");
        fs::create_dir(directory_path.join("target")).unwrap();
        symlink("target", directory_path.join("units")).unwrap();

        helper::try_write_text(&directory_path, "units/a.slk").unwrap();

        let text = fs::read_to_string(directory_path.join("target/a.slk")).unwrap();
        assert_eq!(text, "content");
    }

    #[test]
    fn a_file_that_is_a_symbolic_link_is_replaced_and_its_target_stays() {
        let directory_path = fixture::directory_factory("file_link");
        let base_directory = directory_path.join("base");
        let target_path = directory_path.join("target");
        fs::create_dir(&base_directory).unwrap();
        fs::write(&target_path, "target").unwrap();
        symlink(&target_path, base_directory.join("a.slk")).unwrap();

        helper::try_write_text(&base_directory, "a.slk").unwrap();

        assert_eq!(fs::read_to_string(target_path).unwrap(), "target");
        let text = fs::read_to_string(base_directory.join("a.slk")).unwrap();
        assert_eq!(text, "content");
    }

    #[test]
    fn a_blocked_directory_and_an_occupied_path_are_errors_without_a_temporary_file() {
        let directory_path = fixture::directory_factory("error");
        fs::write(directory_path.join("file"), "").unwrap();
        fs::create_dir_all(directory_path.join("occupied/content")).unwrap();
        let base_directory = directory_path.join("file");

        let errors = [
            helper::try_write_text(&base_directory, "a.slk").unwrap_err(),
            helper::try_write_text(&directory_path, "file/a.slk").unwrap_err(),
            helper::try_write_text(&directory_path, "file/units/a.slk").unwrap_err(),
            helper::try_write_text(&directory_path, "occupied").unwrap_err(),
        ];

        errors
            .iter()
            .for_each(|error| assert!(matches!(error, FileDestinationError::File { .. })));
        assert_eq!(fs::read_dir(directory_path).unwrap().count(), 2);
    }

    #[test]
    fn a_temporary_file_that_remains_is_an_error_with_the_first_error() {
        let directory_path = fixture::directory_factory("removal");
        let file_error = FileDestinationError::from((
            directory_path.as_path(),
            io::Error::from(ErrorKind::NotFound),
        ));

        let outcome = FileDestination::try_remove_temporary_file(&directory_path, file_error);

        let error = outcome.unwrap_err();
        assert!(matches!(error, FileDestinationError::Removal { .. }));
    }
}
