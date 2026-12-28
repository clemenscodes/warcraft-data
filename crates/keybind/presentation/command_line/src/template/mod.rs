use crate::arguments::ProgramError;
use clap::Args;
use domain_driven_design_application::command::SynchronousCommandHandler;
use domain_driven_design_application::layer::{Layer, PresentationLayer};
use keybind_application::template::generator::composition::GeneratorComposition;
use keybind_application::template::generator::{TemplateGeneration, TemplateGenerator};
use keybind_infrastructure_default_text_destination_file_system::DefaultTextDestination;
use keybind_infrastructure_game_source_warcraft::GameSource;
use std::path::PathBuf;
use warcraft_application::catalog::Catalog;
use warcraft_application::catalog::record::CatalogRecord;
use warcraft_application::catalog::source::CatalogSource as _;
use warcraft_infrastructure_catalog_source_json::CatalogSource;

struct TemplateComposition;

impl GeneratorComposition for TemplateComposition {
    type GameSource = GameSource;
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
        let catalog_record = CatalogSource::from(()).try_read_catalog();
        catalog_record
            .map_err(ProgramError::from)
            .and_then(|catalog_record| self.try_generate_template(catalog_record))
    }

    fn try_generate_template(
        &self,
        catalog_record: CatalogRecord<'static>,
    ) -> Result<String, ProgramError> {
        let catalog = Catalog::from(catalog_record.clone());
        let game_source = GameSource::from((catalog, catalog_record));
        let default_text_destination = DefaultTextDestination::from(self.template_path.clone());
        let generator: TemplateGenerator<TemplateComposition> = TemplateGenerator::from((
            game_source,
            default_text_destination,
        ));
        generator.dispatch_command(TemplateGeneration)?;
        Ok(self.template_path.display().to_string())
    }
}
