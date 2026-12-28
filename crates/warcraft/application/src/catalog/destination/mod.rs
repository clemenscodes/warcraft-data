use crate::catalog::record::CatalogRecord;
use domain_driven_design_application::port::DrivenPort;

pub trait CatalogDestination: DrivenPort {
    type CatalogDestinationError;

    fn try_write_catalog(
        &self,
        record: &CatalogRecord<'_>,
    ) -> Result<(), Self::CatalogDestinationError>;
}
