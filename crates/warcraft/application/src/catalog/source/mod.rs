use crate::catalog::record::CatalogRecord;
use domain_driven_design_application::port::DrivenPort;

pub trait CatalogSource: DrivenPort {
    type CatalogSourceError;

    fn try_read_catalog(&self) -> Result<CatalogRecord<'static>, Self::CatalogSourceError>;
}
