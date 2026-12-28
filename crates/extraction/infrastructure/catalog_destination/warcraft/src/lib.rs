mod translation;

use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::anti_corruption_layer::AntiCorruptionLayer;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use extraction_application::catalog_destination;
use extraction_application::catalog_destination::record::CatalogRecord;
use translation::CatalogTranslation;
use warcraft_application::catalog;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CatalogDestination<Destination> {
    destination: Destination,
}

impl<Destination> Layer for CatalogDestination<Destination> {
    type Layer = InfrastructureLayer;
}

impl<Destination> Adapter for CatalogDestination<Destination> {}

impl<Destination> AntiCorruptionLayer for CatalogDestination<Destination> {}

impl<Destination> Port for CatalogDestination<Destination> {}

impl<Destination> DrivenPort for CatalogDestination<Destination> {}

impl<Destination: catalog::destination::CatalogDestination> From<Destination>
    for CatalogDestination<Destination>
{
    fn from(destination: Destination) -> Self {
        Self { destination }
    }
}

impl<Destination: catalog::destination::CatalogDestination> catalog_destination::CatalogDestination
    for CatalogDestination<Destination>
{
    type CatalogDestinationError = Destination::CatalogDestinationError;

    fn try_write_catalog(
        &self,
        record: &CatalogRecord,
    ) -> Result<(), Self::CatalogDestinationError> {
        let translation = CatalogTranslation::from(record);
        let catalog_record = catalog::record::CatalogRecord::from(translation);
        self.destination.try_write_catalog(&catalog_record)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use catalog_destination::CatalogDestination as _;
    use extraction_application::catalog_destination::record::tests::fixture::catalog_record_factory;

    mod fixture {
        use super::*;
        use std::cell::RefCell;

        #[derive(Default)]
        pub(super) struct Destination {
            pub(super) error: Option<String>,
            pub(super) identities: RefCell<Vec<String>>,
        }

        impl Layer for Destination {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for Destination {}

        impl Port for Destination {}

        impl DrivenPort for Destination {}

        impl catalog::destination::CatalogDestination for Destination {
            type CatalogDestinationError = String;

            fn try_write_catalog(
                &self,
                record: &catalog::record::CatalogRecord<'_>,
            ) -> Result<(), Self::CatalogDestinationError> {
                match &self.error {
                    Some(error) => Err(error.clone()),
                    None => {
                        let identities = record.objects.iter().map(|object| object.identity);
                        let mut content = self.identities.borrow_mut();
                        content.extend(identities.map(String::from));
                        Ok(())
                    }
                }
            }
        }
    }

    #[test]
    fn a_catalog_reaches_the_destination_in_the_language_of_the_catalog() {
        let catalog_destination = CatalogDestination::from(fixture::Destination::default());

        catalog_destination
            .try_write_catalog(&catalog_record_factory())
            .unwrap();

        let identities = catalog_destination.destination.identities.take();
        assert_eq!(identities, ["Adef", "afac", "CmdAttack", "hfoo", "Rhme"]);
    }

    #[test]
    fn an_error_of_the_destination_is_the_error_of_the_adapter() {
        let destination = fixture::Destination {
            error: Some(String::from("the disk is full")),
            ..fixture::Destination::default()
        };
        let catalog_destination = CatalogDestination::from(destination);

        let outcome = catalog_destination.try_write_catalog(&catalog_record_factory());

        assert_eq!(outcome, Err(String::from("the disk is full")));
    }
}
