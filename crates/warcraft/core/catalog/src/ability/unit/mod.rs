use crate::object_index::ObjectIndex;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;
use domain_driven_design_application::entity::Entity;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct AbilityUnits {
    units: BTreeMap<ObjectIdentity, Vec<ObjectIdentity>>,
}

impl Layer for AbilityUnits {
    type Layer = DomainLayer;
}

impl ValueObject for AbilityUnits {}

impl From<&ObjectIndex> for AbilityUnits {
    fn from(object_index: &ObjectIndex) -> Self {
        let mut units: BTreeMap<ObjectIdentity, Vec<ObjectIdentity>> = BTreeMap::new();
        for (object, unit) in object_index.unit_objects() {
            let abilities = unit.abilities().iter().chain(unit.hero_abilities());
            let abilities: BTreeSet<ObjectIdentity> = abilities.copied().collect();
            for ability in abilities {
                units.entry(ability).or_default().push(*object.identity());
            }
        }
        Self { units }
    }
}

impl AbilityUnits {
    pub(crate) fn units(&self, ability: ObjectIdentity) -> &[ObjectIdentity] {
        self.units.get(&ability).map_or(&[], Vec::as_slice)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::object_index::tests::fixture::object_index_factory;

    #[test]
    fn an_ability_has_every_unit_that_has_the_ability() {
        let object_index = object_index_factory();
        let ability_units = AbilityUnits::from(&object_index);

        let units = ability_units.units(ObjectIdentity::new("Abur"));

        assert_eq!(units, ["ucrm", "ucry"].map(ObjectIdentity::new));
    }

    #[test]
    fn an_ability_of_a_hero_has_its_hero() {
        let object_index = object_index_factory();
        let ability_units = AbilityUnits::from(&object_index);

        let units = ability_units.units(ObjectIdentity::new("AEim"));

        assert!(units.contains(&ObjectIdentity::new("Edem")));
        assert!(ability_units.units(ObjectIdentity::new("hfoo")).is_empty());
    }
}
