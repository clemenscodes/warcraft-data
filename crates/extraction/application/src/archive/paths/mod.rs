pub mod path;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use path::ArchivePath;
use std::vec;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ArchivePaths {
    archive_paths: Vec<ArchivePath>,
}

impl Layer for ArchivePaths {
    type Layer = ApplicationLayer;
}

impl FromIterator<ArchivePath> for ArchivePaths {
    fn from_iter<Sequence: IntoIterator<Item = ArchivePath>>(sequence: Sequence) -> Self {
        let archive_paths = sequence.into_iter().collect();
        Self { archive_paths }
    }
}

impl IntoIterator for ArchivePaths {
    type Item = ArchivePath;
    type IntoIter = vec::IntoIter<ArchivePath>;

    fn into_iter(self) -> Self::IntoIter {
        self.archive_paths.into_iter()
    }
}
