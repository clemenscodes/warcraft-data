use crate::archive::Archive;
use crate::catalog_destination::CatalogDestination;

pub trait AggregatorComposition {
    type Archive: Archive;
    type CatalogDestination: CatalogDestination;
}
