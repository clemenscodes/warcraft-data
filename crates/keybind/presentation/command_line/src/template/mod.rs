use crate::arguments::ProgramError;
use clap::Args;
use domain_driven_design_core::command::SynchronousCommandHandler;
use domain_driven_design_core::layer::{Layer, PresentationLayer};
use keybind_application::template::generator::composition::GeneratorComposition;
use keybind_application::template::generator::{TemplateGeneration, TemplateGenerator};
use keybind_infrastructure_default_text_destination_file_system::DefaultTextDestination;
use std::path::PathBuf;
use warcraft_infrastructure_catalog_source_json::CatalogSource;

struct TemplateComposition;

impl GeneratorComposition for TemplateComposition {
    type CatalogSource = CatalogSource;
    type DefaultTextDestination = DefaultTextDestination;
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Args)]
pub(crate) struct TemplateArguments {
    #[arg(
        short = 'o',
        long = "output",
        value_name = "FILE",
        help = "The file that receives the template",
        default_value = "crates/keybind/infrastructure/template_catalog/memory/assets/game/default.txt"
    )]
    template_path: PathBuf,
}

impl Layer for TemplateArguments {
    type Layer = PresentationLayer;
}

impl TemplateArguments {
    pub(crate) fn try_compose_report(&self) -> Result<String, ProgramError> {
        let catalog_source = CatalogSource::from(());
        let default_text_destination = DefaultTextDestination::from(self.template_path.clone());
        let generator: TemplateGenerator<TemplateComposition> = TemplateGenerator::from((
            catalog_source,
            default_text_destination,
        ));
        generator.dispatch_command(TemplateGeneration)?;
        Ok(self.template_path.display().to_string())
    }
}
