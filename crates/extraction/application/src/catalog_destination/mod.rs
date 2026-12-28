pub mod record;

use domain_driven_design_application::port::DrivenPort;
use record::CatalogRecord;

pub trait CatalogDestination: DrivenPort {
    type CatalogDestinationError;

    fn try_write_catalog(
        &self,
        record: &CatalogRecord,
    ) -> Result<(), Self::CatalogDestinationError>;
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod fixture {
        use crate::catalog_destination::record::CatalogRecord;
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_application::port::{DrivenPort, Port};
        use std::cell::RefCell;

        #[derive(Default)]
        pub(crate) struct CatalogDestination {
            pub(crate) error: Option<String>,
            records: RefCell<Vec<CatalogRecord>>,
        }

        impl CatalogDestination {
            pub(crate) fn records(&self) -> Vec<CatalogRecord> {
                self.records.borrow().clone()
            }
        }

        impl Layer for CatalogDestination {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for CatalogDestination {}

        impl Port for CatalogDestination {}

        impl DrivenPort for CatalogDestination {}

        impl crate::catalog_destination::CatalogDestination for CatalogDestination {
            type CatalogDestinationError = String;

            fn try_write_catalog(
                &self,
                record: &CatalogRecord,
            ) -> Result<(), Self::CatalogDestinationError> {
                match &self.error {
                    Some(error) => Err(error.clone()),
                    None => {
                        self.records.borrow_mut().push(record.clone());
                        Ok(())
                    }
                }
            }
        }
    }
}
