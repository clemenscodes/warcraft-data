pub mod class;

use crate::document::default_value::DefaultValue;
use crate::document::identity::IdentityRecords;
use class::ItemClassRecord;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_item::{ItemClass, ItemDefinition};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct ItemRecord<'text> {
    #[serde(
        with = "ItemClassRecord",
        skip_serializing_if = "DefaultValue::is_default_value"
    )]
    pub class: ItemClass,
    #[serde(borrow, skip_serializing_if = "DefaultValue::is_default_value")]
    pub abilities: IdentityRecords<'text>,
    #[serde(borrow, skip_serializing_if = "DefaultValue::is_default_value")]
    pub cooldown_group: Option<&'text str>,
}

impl Layer for ItemRecord<'_> {
    type Layer = InfrastructureLayer;
}

impl From<ItemRecord<'static>> for ItemDefinition {
    fn from(record: ItemRecord<'static>) -> Self {
        let ItemRecord {
            class,
            abilities,
            cooldown_group,
        } = record;
        let item_abilities = Vec::from(abilities);
        let item_cooldown_group = cooldown_group.map(ObjectIdentity::from);
        Self::from((class, item_abilities, item_cooldown_group))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_item_reads_from_its_text() {
        let text = r#"{"class":"artifact","abilities":["AIar"],"cooldown_group":"AEar"}"#;

        let record: ItemRecord<'static> = serde_json::from_str(text).unwrap();

        let item = ItemDefinition::from(record.clone());
        assert_eq!(item.class(), ItemClass::Artifact);
        assert_eq!(item.abilities(), [ObjectIdentity::from("AIar")]);
        assert_eq!(
            item.maybe_cooldown_group(),
            Some(ObjectIdentity::from("AEar"))
        );
        assert_eq!(serde_json::to_string(&record).unwrap(), text);
    }
}
