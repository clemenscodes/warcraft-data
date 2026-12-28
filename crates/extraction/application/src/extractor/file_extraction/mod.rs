use crate::archive::paths::path::ArchivePath;
use crate::selection::targets::Targets;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FileExtraction {
    archive_path: ArchivePath,
    targets: Targets,
}

impl Layer for FileExtraction {
    type Layer = ApplicationLayer;
}

impl FileExtraction {
    pub(crate) fn archive_path(&self) -> &ArchivePath {
        &self.archive_path
    }

    pub(crate) fn targets(&self) -> &Targets {
        &self.targets
    }
}

impl From<(ArchivePath, Targets)> for FileExtraction {
    fn from((archive_path, targets): (ArchivePath, Targets)) -> Self {
        Self {
            archive_path,
            targets,
        }
    }
}
