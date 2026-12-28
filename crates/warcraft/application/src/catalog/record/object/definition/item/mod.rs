use crate::item::ItemClass;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_object::ItemDefinition;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ItemRecord<'text> {
    pub class: ItemClass,
    pub abilities: Vec<&'text str>,
    pub cooldown_group: Option<&'text str>,
}

impl Layer for ItemRecord<'_> {
    type Layer = ApplicationLayer;
}

impl From<ItemRecord<'static>> for ItemDefinition {
    fn from(record: ItemRecord<'static>) -> Self {
        let ItemRecord {
            class,
            abilities,
            cooldown_group,
        } = record;
        let item_class = warcraft_core_object::ItemClass::from(class);
        let item_abilities = abilities.into_iter().map(ObjectIdentity::from).collect();
        let item_cooldown_group = cooldown_group.map(ObjectIdentity::from);
        Self::from((item_class, item_abilities, item_cooldown_group))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_record_of_an_item_converts_into_its_counterpart_of_the_core() {
        let record = ItemRecord {
            class: ItemClass::Artifact,
            abilities: vec!["AIar"],
            cooldown_group: Some("AEar"),
        };

        let counterpart = ItemDefinition::from(record);

        let expectation = ItemDefinition::from((
            warcraft_core_object::ItemClass::Artifact,
            vec![ObjectIdentity::from("AIar")],
            Some(ObjectIdentity::from("AEar")),
        ));
        assert_eq!(counterpart, expectation);
    }
}
