use crate::arguments::ProgramError;
use crate::catalog::CatalogArguments;
use crate::files::FileArguments;
use crate::paths::PathArguments;
use crate::report::ProgramReport;
use clap::Subcommand;
use domain_driven_design_application::layer::{Layer, PresentationLayer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Subcommand)]
pub(crate) enum Request {
    #[command(about = "Extracts the catalog into its document")]
    Catalog {
        #[command(flatten)]
        arguments: CatalogArguments,
    },
    #[command(about = "Extracts files of the archive")]
    Files {
        #[command(flatten)]
        arguments: FileArguments,
    },
    #[command(about = "Extracts images of the archive as Portable Network Graphics")]
    Images {
        #[command(flatten)]
        arguments: FileArguments,
    },
    #[command(about = "Lists the paths of the archive")]
    Paths {
        #[command(flatten)]
        arguments: PathArguments,
    },
}

impl Layer for Request {
    type Layer = PresentationLayer;
}

impl Request {
    pub(crate) fn try_compose_report(&self) -> Result<ProgramReport, ProgramError> {
        match self {
            Self::Catalog { arguments } => arguments.try_compose_report(),
            Self::Files { arguments } => arguments.try_extract_files(),
            Self::Images { arguments } => arguments.try_extract_images(),
            Self::Paths { arguments } => arguments.try_compose_report(),
        }
    }
}
