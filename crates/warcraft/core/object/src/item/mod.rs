mod class;

use alloc::vec::Vec;
pub use class::ItemClass;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ItemDefinition {
    class: ItemClass,
    abilities: Vec<ObjectIdentity>,
    cooldown_group: Option<ObjectIdentity>,
}

impl Layer for ItemDefinition {
    type Layer = DomainLayer;
}

impl ValueObject for ItemDefinition {}

impl ItemDefinition {
    pub fn class(&self) -> ItemClass {
        self.class
    }

    pub fn abilities(&self) -> &[ObjectIdentity] {
        &self.abilities
    }

    pub fn maybe_cooldown_group(&self) -> Option<ObjectIdentity> {
        self.cooldown_group
    }
}

impl From<(ItemClass, Vec<ObjectIdentity>, Option<ObjectIdentity>)> for ItemDefinition {
    fn from(
        (class, abilities, cooldown_group): (
            ItemClass,
            Vec<ObjectIdentity>,
            Option<ObjectIdentity>,
        ),
    ) -> Self {
        Self {
            class,
            abilities,
            cooldown_group,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn an_item_contains_its_class_its_abilities_and_its_cooldown_group() {
        let class = ItemClass::ChargedItem;
        let abilities = vec![ObjectIdentity::new("AIhe")];
        let cooldown_group = Some(ObjectIdentity::new("AIhe"));

        let item = ItemDefinition::from((class, abilities, cooldown_group));

        assert_eq!(item.class(), ItemClass::ChargedItem);
        assert_eq!(item.abilities(), [ObjectIdentity::new("AIhe")]);
        assert_eq!(
            item.maybe_cooldown_group(),
            Some(ObjectIdentity::new("AIhe"))
        );
    }
}
