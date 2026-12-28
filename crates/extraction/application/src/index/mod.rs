pub mod query;

use crate::archive::Archive;
use crate::archive::paths::ArchivePaths;
use crate::selection::Selection;
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::SynchronousQueryHandler;
use query::PathQuery;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ArchiveIndex<ArchiveType> {
    archive: ArchiveType,
}

impl<ArchiveType> Layer for ArchiveIndex<ArchiveType> {
    type Layer = ApplicationLayer;
}

impl<ArchiveType> ApplicationService for ArchiveIndex<ArchiveType> {}

impl<ArchiveType> From<ArchiveType> for ArchiveIndex<ArchiveType> {
    fn from(archive: ArchiveType) -> Self {
        Self { archive }
    }
}

impl<ArchiveType: Archive> SynchronousQueryHandler<PathQuery<ArchiveType::ArchiveError>>
    for ArchiveIndex<ArchiveType>
{
    fn resolve_query(
        &self,
        query: PathQuery<ArchiveType::ArchiveError>,
    ) -> Result<ArchivePaths, ArchiveType::ArchiveError> {
        let path_pattern = query.path_pattern();
        self.archive.try_list_paths().map(|archive_paths| {
            archive_paths
                .into_iter()
                .filter(|archive_path| {
                    let targets = path_pattern.select_targets(archive_path);
                    targets.target_count() > 0
                })
                .collect()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::paths::path::ArchivePath;
    use crate::archive::tests::fixture;
    use crate::selection::pattern::PathPattern;

    #[test]
    fn an_index_lists_the_paths_that_contain_the_pattern_of_a_query() {
        let archive = fixture::Archive::from([("units/a.txt", None), ("scripts/common.j", None)]);
        let index = ArchiveIndex::from(archive);
        let query = PathQuery::from(PathPattern::from("Common"));

        let archive_paths = index.resolve_query(query);

        let archive_path = ArchivePath::from(String::from("scripts/common.j"));
        assert_eq!(archive_paths, Ok(ArchivePaths::from_iter([archive_path])));
    }

    #[test]
    fn an_archive_that_lists_no_paths_is_an_error() {
        let archive = fixture::Archive::from([]);
        let index = ArchiveIndex::from(archive);
        let query = PathQuery::from(PathPattern::default());

        let error = index.resolve_query(query);

        assert_eq!(error, Err(String::from("the archive is empty")));
    }
}
