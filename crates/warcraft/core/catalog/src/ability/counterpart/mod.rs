mod role;

use crate::object_index::ObjectIndex;
use crate::tier::UnitTiers;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use role::AbilityRole;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct CounterpartIndex {
    counterparts: BTreeMap<ObjectIdentity, Vec<ObjectIdentity>>,
}

impl Layer for CounterpartIndex {
    type Layer = DomainLayer;
}

impl ValueObject for CounterpartIndex {}

impl From<(&ObjectIndex, &[UnitTiers])> for CounterpartIndex {
    fn from((object_index, unit_tiers): (&ObjectIndex, &[UnitTiers])) -> Self {
        let mut counterparts: BTreeMap<ObjectIdentity, Vec<ObjectIdentity>> = BTreeMap::new();
        for unit_tiers in unit_tiers {
            let role_abilities = Self::group_abilities(object_index, unit_tiers);
            for abilities in role_abilities
                .values()
                .filter(|abilities| abilities.len() > 1)
            {
                for ability in abilities {
                    let ability_counterparts = counterparts.entry(*ability).or_default();
                    let candidates = abilities.iter().filter(|candidate| *candidate != ability);
                    ability_counterparts.extend(candidates);
                }
            }
        }
        let counterparts = counterparts
            .into_iter()
            .map(|(ability, ability_counterparts)| {
                (ability, Self::remove_duplicates(ability_counterparts))
            });
        Self {
            counterparts: counterparts.collect(),
        }
    }
}

impl CounterpartIndex {
    pub(crate) fn counterparts(&self, ability: ObjectIdentity) -> &[ObjectIdentity] {
        self.counterparts.get(&ability).map_or(&[], Vec::as_slice)
    }

    fn group_abilities(
        object_index: &ObjectIndex,
        unit_tiers: &UnitTiers,
    ) -> BTreeMap<AbilityRole, Vec<ObjectIdentity>> {
        let units = unit_tiers.units().iter();
        let units = units.filter_map(|unit| object_index.maybe_unit(*unit));
        let abilities = units.flat_map(|unit| unit.abilities().iter().chain(unit.hero_abilities()));
        let mut role_abilities: BTreeMap<AbilityRole, Vec<ObjectIdentity>> = BTreeMap::new();
        for ability in abilities {
            let ability_role = object_index.maybe_ability(*ability).and_then(|definition| {
                let code = definition.maybe_code();
                code.zip(definition.maybe_default_button_position())
            });
            if let Some(ability_role) = ability_role.map(AbilityRole::from) {
                role_abilities
                    .entry(ability_role)
                    .or_default()
                    .push(*ability);
            }
        }
        let role_abilities = role_abilities
            .into_iter()
            .map(|(ability_role, abilities)| (ability_role, Self::remove_duplicates(abilities)));
        role_abilities.collect()
    }

    fn remove_duplicates(abilities: Vec<ObjectIdentity>) -> Vec<ObjectIdentity> {
        let distinct_abilities = Vec::with_capacity(abilities.len());
        abilities
            .into_iter()
            .fold(distinct_abilities, |mut abilities, ability| {
                if !abilities.contains(&ability) {
                    abilities.push(ability);
                }
                abilities
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::object_index::tests::fixture::object_index_factory;

    mod fixture {
        use super::*;

        pub(super) fn counterpart_index_factory(texts: &[&'static str]) -> CounterpartIndex {
            let units: Vec<ObjectIdentity> = texts
                .iter()
                .copied()
                .map(ObjectIdentity::new)
                .collect();
            let unit_tiers = [UnitTiers::from(units)];
            let object_index = object_index_factory();
            CounterpartIndex::from((&object_index, &unit_tiers[..]))
        }
    }

    #[test]
    fn different_abilities_in_one_role_are_counterparts_of_each_other() {
        let counterpart_index = fixture::counterpart_index_factory(&["ucs1", "ucs2", "ucs3"]);
        let abilities = ["Abu2", "Abu3"].map(ObjectIdentity::new);

        let counterparts = abilities.map(|ability| counterpart_index.counterparts(ability));

        assert_eq!(counterparts, [&abilities[1..], &abilities[..1]]);
    }

    #[test]
    fn three_abilities_in_one_role_have_two_counterparts_each() {
        let counterpart_index = fixture::counterpart_index_factory(&[
            "ncg1", "ncg2", "ncg3", "ncgb",
        ]);
        let abilities = ["Asdg", "Asd2", "Asd3"].map(ObjectIdentity::new);

        let counterparts = abilities.map(|ability| counterpart_index.counterparts(ability));

        assert!(
            counterparts
                .iter()
                .all(|counterparts| counterparts.len() == 2)
        );
        assert!(counterparts[0].contains(&abilities[1]));
        assert!(counterparts[0].contains(&abilities[2]));
        assert!(counterparts[1].contains(&abilities[0]));
    }

    #[test]
    fn an_ability_every_tier_has_is_no_counterpart() {
        let counterpart_index = fixture::counterpart_index_factory(&["osw1", "osw2", "osw3"]);
        let abilities = ["Asal", "ACct"].map(ObjectIdentity::new);

        let counterparts = abilities.map(|ability| counterpart_index.counterparts(ability));

        assert!(
            counterparts
                .iter()
                .all(|counterparts| counterparts.is_empty())
        );
        assert_eq!(counterpart_index, CounterpartIndex::default());
    }

    #[test]
    fn abilities_in_different_roles_are_no_counterparts() {
        let counterpart_index = fixture::counterpart_index_factory(&["Hpal", "Edem"]);
        let ability = ObjectIdentity::new("AHhb");

        let counterparts = counterpart_index.counterparts(ability);

        assert!(counterparts.is_empty());
    }
}
