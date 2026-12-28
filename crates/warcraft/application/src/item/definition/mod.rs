use crate::identity::ObjectIdentity;
use crate::item::ItemClass;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct ItemDefinition<'catalog> {
    item: &'catalog warcraft_core_object::ItemDefinition,
}

impl Layer for ItemDefinition<'_> {
    type Layer = ApplicationLayer;
}

impl ReadModel for ItemDefinition<'_> {}

impl<'catalog> From<&'catalog warcraft_core_object::ItemDefinition> for ItemDefinition<'catalog> {
    fn from(item: &'catalog warcraft_core_object::ItemDefinition) -> Self {
        Self { item }
    }
}

impl<'catalog> ItemDefinition<'catalog> {
    pub fn class(&self) -> ItemClass {
        ItemClass::from(self.item.class())
    }

    pub fn abilities(&self) -> impl Iterator<Item = ObjectIdentity> + use<'catalog> {
        ObjectIdentity::resolve_identities(self.item.abilities())
    }

    pub fn maybe_cooldown_group(&self) -> Option<ObjectIdentity> {
        self.item.maybe_cooldown_group().map(ObjectIdentity::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::record::object::definition::item::ItemRecord;

    #[test]
    fn an_item_reads_as_its_record_states() {
        let record = ItemRecord {
            class: ItemClass::Artifact,
            abilities: vec!["AIar"],
            cooldown_group: Some("AEar"),
        };
        let core_definition = warcraft_core_object::ItemDefinition::from(record);

        let definition = ItemDefinition::from(&core_definition);

        assert_eq!(definition.class(), ItemClass::Artifact);
        assert_eq!(
            definition.maybe_cooldown_group(),
            Some(ObjectIdentity::new("AEar"))
        );
        assert!(definition.abilities().eq([ObjectIdentity::new("AIar")]));
    }
}
