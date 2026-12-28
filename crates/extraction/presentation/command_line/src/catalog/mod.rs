use crate::arguments::ProgramError;
use crate::installation::Installation;
use crate::report::ProgramReport;
use clap::Args;
use domain_driven_design_application::command::SynchronousCommandHandler;
use domain_driven_design_application::layer::{Layer, PresentationLayer};
use extraction_application::aggregator::Aggregator;
use extraction_application::aggregator::catalog_extraction::CatalogExtraction;
use extraction_application::aggregator::composition::AggregatorComposition;
use extraction_infrastructure_archive_casc::Archive;
use extraction_infrastructure_catalog_destination_warcraft::CatalogDestination;
use std::path::PathBuf;
use warcraft_infrastructure_catalog_destination_json::CatalogDestination as DocumentDestination;

struct CatalogComposition;

impl AggregatorComposition for CatalogComposition {
    type Archive = Archive;
    type CatalogDestination = CatalogDestination<DocumentDestination>;
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Args)]
pub(crate) struct CatalogArguments {
    #[command(flatten)]
    installation: Installation,
    #[arg(
        short = 'o',
        long = "output",
        value_name = "FILE",
        help = "The document that receives the catalog",
        default_value = "crates/warcraft/infrastructure/catalog/source/json/assets/game/catalog.json"
    )]
    document_path: PathBuf,
}

impl Layer for CatalogArguments {
    type Layer = PresentationLayer;
}

impl CatalogArguments {
    pub(crate) fn try_compose_report(&self) -> Result<ProgramReport, ProgramError> {
        let archive = self.installation.try_open_archive()?;
        let document_destination = DocumentDestination::from(self.document_path.clone());
        let catalog_destination = CatalogDestination::from(document_destination);
        let aggregator: Aggregator<CatalogComposition> = Aggregator::from((
            archive,
            catalog_destination,
        ));
        let document_path = self.document_path.display();
        let report = ProgramReport::from_iter([document_path]);
        aggregator
            .dispatch_command(CatalogExtraction)
            .map_err(ProgramError::from)
            .and(Ok(report))
    }
}
