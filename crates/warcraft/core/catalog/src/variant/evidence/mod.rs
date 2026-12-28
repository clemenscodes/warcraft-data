use crate::object_index::ObjectIndex;
use crate::tier::UnitTiers;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec;
use alloc::vec::Vec;
use domain_driven_design_application::entity::Entity;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_unit::UnitKind;
use warcraft_core_upgrade::UnitSwap;

const SUMMON_TIERS: [&[ObjectIdentity]; 3] = [
    &[
        ObjectIdentity::new("ucs1"),
        ObjectIdentity::new("ucs2"),
        ObjectIdentity::new("ucs3"),
    ],
    &[ObjectIdentity::new("ucsB"), ObjectIdentity::new("ucsC")],
    &[
        ObjectIdentity::new("ncg1"),
        ObjectIdentity::new("ncg2"),
        ObjectIdentity::new("ncg3"),
        ObjectIdentity::new("ncgb"),
    ],
];

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct TierEvidence {
    unit_tiers: Vec<UnitTiers>,
}

impl Layer for TierEvidence {
    type Layer = DomainLayer;
}

impl ValueObject for TierEvidence {}

impl From<(&ObjectIndex, &[UnitTiers], &[UnitSwap])> for TierEvidence {
    fn from(
        (object_index, unit_tiers, unit_swaps): (&ObjectIndex, &[UnitTiers], &[UnitSwap]),
    ) -> Self {
        let game_tiers = unit_tiers.iter().map(UnitTiers::units);
        let swap_tiers = unit_swaps.iter().map(|unit_swap| {
            let units = vec![unit_swap.former_unit(), unit_swap.replacement_unit()];
            Self::select_soldiers(object_index, &units)
        });
        let hero_tiers = Self::compose_hero_tiers(object_index);
        let unit_tiers = game_tiers
            .chain(SUMMON_TIERS)
            .map(|units| Self::select_soldiers(object_index, units))
            .chain(swap_tiers)
            .chain(hero_tiers)
            .filter(|unit_tiers| unit_tiers.units().len() > 1);
        Self {
            unit_tiers: unit_tiers.collect(),
        }
    }
}

impl TierEvidence {
    pub(crate) fn unit_tiers(&self) -> &[UnitTiers] {
        &self.unit_tiers
    }

    fn select_soldiers(object_index: &ObjectIndex, units: &[ObjectIdentity]) -> UnitTiers {
        let soldiers = units.iter().copied().filter(|unit| {
            let definition = object_index.maybe_unit(*unit);
            definition.is_some_and(|definition| definition.kind() != UnitKind::Hero)
        });
        let soldiers: Vec<ObjectIdentity> = soldiers.collect();
        UnitTiers::from(soldiers)
    }

    fn compose_hero_tiers(object_index: &ObjectIndex) -> Vec<UnitTiers> {
        let products: BTreeSet<ObjectIdentity> = object_index
            .unit_objects()
            .flat_map(|(_, unit)| unit.trained_units().iter().chain(unit.sold_units()))
            .copied()
            .collect();
        let mut hero_units: BTreeMap<&str, Vec<ObjectIdentity>> = BTreeMap::new();
        for (object, unit) in object_index.unit_objects() {
            let hero_name = object
                .names()
                .first()
                .filter(|name| !name.is_empty() && unit.kind() == UnitKind::Hero);
            if let Some(name) = hero_name {
                hero_units.entry(name).or_default().push(*object.identity());
            }
        }
        let hero_tiers = hero_units
            .into_values()
            .map(|hero_units| Self::sort_hero_units(&products, hero_units));
        hero_tiers.collect()
    }

    fn sort_hero_units(
        products: &BTreeSet<ObjectIdentity>,
        hero_units: Vec<ObjectIdentity>,
    ) -> UnitTiers {
        let (canonical_units, mut units): (Vec<ObjectIdentity>, Vec<ObjectIdentity>) = hero_units
            .into_iter()
            .partition(|hero| products.contains(hero));
        match canonical_units.as_slice() {
            [canonical_unit] => {
                units.sort_unstable();
                units.push(*canonical_unit);
                UnitTiers::from(units)
            }
            _ => UnitTiers::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;
    use warcraft_core_object::{Object, ObjectBlueprint, ObjectDefinition};
    use warcraft_core_unit::{UnitBlueprint, UnitDefinition};

    mod fixture {
        use super::*;

        pub(super) fn soldier_factory(text: &'static str) -> Object {
            Object::from(ObjectBlueprint {
                identity: ObjectIdentity::new(text),
                ..ObjectBlueprint::default()
            })
        }

        pub(super) fn hero_factory(text: &'static str) -> Object {
            let hero = UnitDefinition::from(UnitBlueprint {
                kind: UnitKind::Hero,
                ..UnitBlueprint::default()
            });
            Object::from(ObjectBlueprint {
                identity: ObjectIdentity::new(text),
                names: vec![String::from("Alchemist")],
                definition: ObjectDefinition::from(hero),
                ..ObjectBlueprint::default()
            })
        }

        pub(super) fn structure_factory(hero_units: &[&'static str]) -> Object {
            let trained_units = hero_units.iter().copied().map(ObjectIdentity::new);
            let structure = UnitDefinition::from(UnitBlueprint {
                kind: UnitKind::Structure,
                trained_units: trained_units.collect(),
                ..UnitBlueprint::default()
            });
            Object::from(ObjectBlueprint {
                identity: ObjectIdentity::new("ntav"),
                definition: ObjectDefinition::from(structure),
                ..ObjectBlueprint::default()
            })
        }

        pub(super) fn unit_tiers_factory(texts: &[&'static str]) -> UnitTiers {
            let units: Vec<ObjectIdentity> = texts
                .iter()
                .copied()
                .map(ObjectIdentity::new)
                .collect();
            UnitTiers::from(units)
        }
    }

    #[test]
    fn the_tiers_of_the_game_remain_in_their_order() {
        let objects = ["osw1", "osw2", "osw3"].map(fixture::soldier_factory);
        let object_index = ObjectIndex::from(objects.to_vec());
        let unit_tiers = [fixture::unit_tiers_factory(&["osw1", "osw2", "osw3"])];

        let tier_evidence = TierEvidence::from((&object_index, &unit_tiers[..], &[][..]));

        assert_eq!(tier_evidence.unit_tiers(), unit_tiers);
    }

    #[test]
    fn a_tier_that_is_no_soldier_is_left_out() {
        let objects = [
            fixture::soldier_factory("osw1"),
            fixture::hero_factory("osw2"),
            fixture::soldier_factory("osw3"),
        ];
        let object_index = ObjectIndex::from(objects.to_vec());
        let unit_tiers = [fixture::unit_tiers_factory(&[
            "osw1", "osw2", "osw3", "Reuv",
        ])];

        let tier_evidence = TierEvidence::from((&object_index, &unit_tiers[..], &[][..]));

        let expectation = [fixture::unit_tiers_factory(&["osw1", "osw3"])];
        assert_eq!(tier_evidence.unit_tiers(), expectation);
    }

    #[test]
    fn a_single_unit_is_no_evidence() {
        let object_index = ObjectIndex::from(vec![fixture::soldier_factory("osw1")]);
        let unit_tiers = [fixture::unit_tiers_factory(&["osw1", "osw2"])];

        let tier_evidence = TierEvidence::from((&object_index, &unit_tiers[..], &[][..]));

        assert_eq!(tier_evidence, TierEvidence::default());
    }

    #[test]
    fn a_swap_leads_from_the_former_unit_to_its_replacement() {
        let objects = ["ohun", "otbk", "hmtt"].map(fixture::soldier_factory);
        let object_index = ObjectIndex::from(objects.to_vec());
        let unit_swaps = [("ohun", "otbk"), ("hmtt", "hrtt")].map(
            |(former_unit, replacement_unit)| {
                let former_unit = ObjectIdentity::new(former_unit);
                UnitSwap::from((former_unit, ObjectIdentity::new(replacement_unit)))
            },
        );

        let tier_evidence = TierEvidence::from((&object_index, &[][..], &unit_swaps[..]));

        let expectation = [fixture::unit_tiers_factory(&["ohun", "otbk"])];
        assert_eq!(tier_evidence.unit_tiers(), expectation);
    }

    #[test]
    fn the_only_trained_hero_of_a_name_is_the_strongest() {
        let objects = [
            fixture::hero_factory("Nalm"),
            fixture::hero_factory("Nalc"),
            fixture::hero_factory("Nal2"),
            fixture::structure_factory(&["Nalc"]),
        ];
        let object_index = ObjectIndex::from(objects.to_vec());

        let tier_evidence = TierEvidence::from((&object_index, &[][..], &[][..]));

        let expectation = [fixture::unit_tiers_factory(&["Nal2", "Nalm", "Nalc"])];
        assert_eq!(tier_evidence.unit_tiers(), expectation);
    }

    #[test]
    fn heroes_of_a_name_are_no_evidence_without_exactly_one_trained_hero() {
        let structures = [&[][..], &["Nalc", "Nalm"][..]].map(fixture::structure_factory);
        let object_indexes = structures.map(|structure| {
            let hero_units = ["Nalc", "Nalm"].map(fixture::hero_factory);
            ObjectIndex::from([hero_units.to_vec(), vec![structure]].concat())
        });

        let tier_evidences = object_indexes
            .map(|object_index| TierEvidence::from((&object_index, &[][..], &[][..])));

        assert_eq!(
            tier_evidences,
            [TierEvidence::default(), TierEvidence::default()]
        );
    }

    #[test]
    fn a_hero_alone_in_its_name_is_no_evidence() {
        let objects = [
            fixture::hero_factory("Nalc"),
            fixture::structure_factory(&["Nalc"]),
        ];
        let object_index = ObjectIndex::from(objects.to_vec());

        let tier_evidence = TierEvidence::from((&object_index, &[][..], &[][..]));

        assert_eq!(tier_evidence, TierEvidence::default());
    }
}
