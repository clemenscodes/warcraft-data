pub mod document;

mod error;
mod game_document;

use document::CatalogDocument;
use domain_driven_design_core::adapter::Adapter;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use domain_driven_design_core::port::{DrivenPort, Port};
pub use error::DocumentError;
use warcraft_core_catalog::Catalog;

const GAME_DOCUMENT: &str = include_str!("../assets/game/catalog.json");

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct CatalogSource {
    document_text: &'static str,
}

impl Layer for CatalogSource {
    type Layer = InfrastructureLayer;
}

impl Adapter for CatalogSource {}

impl Port for CatalogSource {}

impl DrivenPort for CatalogSource {}

impl From<()> for CatalogSource {
    fn from((): ()) -> Self {
        Self::from(GAME_DOCUMENT)
    }
}

impl From<&'static str> for CatalogSource {
    fn from(document_text: &'static str) -> Self {
        Self { document_text }
    }
}

impl warcraft_application::catalog_source::CatalogSource for CatalogSource {
    type CatalogSourceError = DocumentError;

    fn try_read_catalog(&self) -> Result<Catalog, Self::CatalogSourceError> {
        CatalogDocument::try_from(self.document_text).map(Catalog::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use warcraft_application::catalog_source::CatalogSource as _;
    use warcraft_core_identity::ObjectIdentity;

    #[test]
    fn the_embedded_document_reads_as_the_complete_catalog() {
        let catalog_source = CatalogSource::from(());

        let catalog = catalog_source.try_read_catalog().unwrap();

        let object = catalog.maybe_object(ObjectIdentity::from("HFOO")).unwrap();
        assert_eq!(object.names(), ["Footman"]);
    }

    #[test]
    fn the_embedded_document_is_the_text_its_records_serialize_as() {
        let document = CatalogDocument::try_from(GAME_DOCUMENT).unwrap();
        let mut bytes: Vec<u8> = Vec::new();

        document.try_serialize_document(&mut bytes).unwrap();

        assert!(bytes == GAME_DOCUMENT.as_bytes());
    }

    #[test]
    fn a_text_that_is_no_document_is_an_error() {
        let catalog_source = CatalogSource::from("{}");

        let error = catalog_source.try_read_catalog().unwrap_err();

        let text = error.to_string();
        assert!(text.contains("missing field `objects`"));
    }
}
