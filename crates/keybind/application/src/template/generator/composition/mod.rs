use crate::template::default_text::destination::DefaultTextDestination;
use warcraft_application::catalog_source::CatalogSource;

pub trait GeneratorComposition {
    type CatalogSource: CatalogSource;
    type DefaultTextDestination: DefaultTextDestination;
}
