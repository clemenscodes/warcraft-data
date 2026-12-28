use crate::arguments::ProgramError;
use crate::installation::Installation;
use crate::report::ProgramReport;
use clap::Args;
use domain_driven_design_application::layer::{Layer, PresentationLayer};
use domain_driven_design_application::query::SynchronousQueryHandler;
use extraction_application::index::ArchiveIndex;
use extraction_application::index::query::PathQuery;
use extraction_application::selection::pattern::PathPattern;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Args)]
pub(crate) struct PathArguments {
    #[command(flatten)]
    installation: Installation,
    #[arg(
        value_name = "PATTERN",
        help = "A part of the paths to list, in any case",
        default_value = ""
    )]
    pattern: String,
}

impl Layer for PathArguments {
    type Layer = PresentationLayer;
}

impl PathArguments {
    pub(crate) fn try_compose_report(&self) -> Result<ProgramReport, ProgramError> {
        let archive = self.installation.try_open_archive()?;
        let archive_index = ArchiveIndex::from(archive);
        let path_pattern = PathPattern::from(self.pattern.as_str());
        archive_index
            .resolve_query(PathQuery::from(path_pattern))
            .map(ProgramReport::from_iter)
            .map_err(ProgramError::from)
    }
}
