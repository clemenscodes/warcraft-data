use domain_driven_design_core::port::DrivenPort;
use warcraft_core_catalog::Catalog;

pub trait CatalogSource: DrivenPort {
    type CatalogSourceError;

    fn try_read_catalog(&self) -> Result<Catalog, Self::CatalogSourceError>;
}
