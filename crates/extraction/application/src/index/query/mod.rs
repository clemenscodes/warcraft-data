use crate::archive::paths::ArchivePaths;
use crate::selection::pattern::PathPattern;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;
use std::marker::PhantomData;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PathQuery<ArchiveError> {
    path_pattern: PathPattern,
    archive_error: PhantomData<fn() -> ArchiveError>,
}

impl<ArchiveError> Layer for PathQuery<ArchiveError> {
    type Layer = ApplicationLayer;
}

impl<ArchiveError> Query for PathQuery<ArchiveError> {
    type Output = Result<ArchivePaths, ArchiveError>;
}

impl<ArchiveError> PathQuery<ArchiveError> {
    pub(crate) fn path_pattern(&self) -> &PathPattern {
        &self.path_pattern
    }
}

impl<ArchiveError> From<PathPattern> for PathQuery<ArchiveError> {
    fn from(path_pattern: PathPattern) -> Self {
        Self {
            path_pattern,
            archive_error: PhantomData,
        }
    }
}
