use crate::arguments::ProgramError;
use crate::template::TemplateArguments;
use clap::Subcommand;
use domain_driven_design_application::layer::{Layer, PresentationLayer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Subcommand)]
pub(crate) enum Request {
    #[command(about = "Generates the default template from the catalog of the game")]
    Template {
        #[command(flatten)]
        arguments: TemplateArguments,
    },
}

impl Layer for Request {
    type Layer = PresentationLayer;
}

impl Request {
    pub(crate) fn try_compose_report(&self) -> Result<String, ProgramError> {
        match self {
            Self::Template { arguments } => arguments.try_compose_report(),
        }
    }
}
