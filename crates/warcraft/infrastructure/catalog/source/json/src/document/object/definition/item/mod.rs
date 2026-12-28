pub mod class;

use crate::document::default_value::DefaultValue;
use crate::document::identity::IdentityDocuments;
use class::ItemClassDocument;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::catalog::record::object::definition::item::ItemRecord;
use warcraft_application::item::ItemClass;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct ItemDocument<'text> {
    #[serde(
        with = "ItemClassDocument",
        skip_serializing_if = "DefaultValue::is_default_value"
    )]
    pub class: ItemClass,
    #[serde(borrow, skip_serializing_if = "DefaultValue::is_default_value")]
    pub abilities: IdentityDocuments<'text>,
    #[serde(borrow, skip_serializing_if = "DefaultValue::is_default_value")]
    pub cooldown_group: Option<&'text str>,
}

impl Layer for ItemDocument<'_> {
    type Layer = InfrastructureLayer;
}

impl<'text> From<ItemRecord<'text>> for ItemDocument<'text> {
    fn from(record: ItemRecord<'text>) -> Self {
        let ItemRecord {
            class,
            abilities,
            cooldown_group,
        } = record;
        Self {
            class,
            abilities: IdentityDocuments::from(abilities),
            cooldown_group,
        }
    }
}

impl<'text> From<ItemDocument<'text>> for ItemRecord<'text> {
    fn from(document: ItemDocument<'text>) -> Self {
        let ItemDocument {
            class,
            abilities,
            cooldown_group,
        } = document;
        Self {
            class,
            abilities: Vec::from(abilities),
            cooldown_group,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOCUMENT_TEXT: &str = r#"{"class":"artifact","abilities":["AIar"],"cooldown_group":"AEar"}"#;

    mod fixture {
        use super::*;

        pub(super) fn record_factory() -> ItemRecord<'static> {
            ItemRecord {
                class: ItemClass::Artifact,
                abilities: vec!["AIar"],
                cooldown_group: Some("AEar"),
            }
        }
    }

    #[test]
    fn an_item_reads_from_its_text() {
        let record = fixture::record_factory();

        let document: ItemDocument<'static> = serde_json::from_str(DOCUMENT_TEXT).unwrap();

        assert_eq!(ItemRecord::from(document), record);
    }

    #[test]
    fn an_item_serializes_as_its_text() {
        let record = fixture::record_factory();

        let document = ItemDocument::from(record);

        let text = serde_json::to_string(&document).unwrap();
        assert_eq!(text, DOCUMENT_TEXT);
    }
}
