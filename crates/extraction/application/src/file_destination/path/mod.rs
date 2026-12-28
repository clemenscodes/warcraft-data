use crate::archive::paths::path::ArchivePath;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DestinationPath {
    path: PathBuf,
}

impl Layer for DestinationPath {
    type Layer = ApplicationLayer;
}

impl DestinationPath {
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn replace_extension(&self, file_extension: &str) -> Self {
        let path = self.path.with_extension(file_extension);
        Self { path }
    }
}

impl From<PathBuf> for DestinationPath {
    fn from(path: PathBuf) -> Self {
        Self { path }
    }
}

impl From<&ArchivePath> for DestinationPath {
    fn from(archive_path: &ArchivePath) -> Self {
        let path = PathBuf::from(archive_path.text());
        Self { path }
    }
}

impl fmt::Display for DestinationPath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.path.display())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_destination_of_a_path_of_the_archive_is_that_path() {
        let archive_path = ArchivePath::from(String::from(r"war3.w3mod:units\a.dds"));

        let destination_path = DestinationPath::from(&archive_path);

        let expectation = PathBuf::from("war3.w3mod:units/a.dds");
        assert_eq!(destination_path.path(), expectation);
        assert_eq!(destination_path.to_string(), "war3.w3mod:units/a.dds");
    }

    #[test]
    fn a_replaced_extension_leaves_the_name_of_the_file() {
        let path = PathBuf::from("icons/btnfootman.dds");
        let destination_path = DestinationPath::from(path);

        let image_path = destination_path.replace_extension("png");

        assert_eq!(image_path.to_string(), "icons/btnfootman.png");
    }
}
