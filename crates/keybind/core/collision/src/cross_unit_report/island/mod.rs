use crate::cross_unit_report::affected_unit::AffectedUnit;
use crate::cross_unit_report::colliding_slot::CollidingSlot;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_identity::ObjectIdentity;
use keybind_core_slot::SlotIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct Island {
    object_identities: BTreeSet<ObjectIdentity>,
    slot_identities: BTreeSet<SlotIdentity>,
    affected_units: Vec<AffectedUnit>,
}

impl Layer for Island {
    type Layer = DomainLayer;
}

impl ValueObject for Island {}

impl Island {
    pub(crate) fn compose_islands(affected_units: impl Iterator<Item = AffectedUnit>) -> Vec<Self> {
        affected_units.fold(Vec::new(), |islands, affected_unit| {
            let (connected_islands, mut islands): (Vec<Self>, Vec<Self>) = islands
                .into_iter()
                .partition(|island| island.has_shared_object(&affected_unit));
            let island = connected_islands
                .into_iter()
                .fold(Self::default(), Self::merge_island)
                .insert_unit(affected_unit);
            islands.push(island);
            islands
        })
    }

    pub(crate) fn slot_identities(&self) -> &BTreeSet<SlotIdentity> {
        &self.slot_identities
    }

    pub(crate) fn affected_units(self) -> Vec<AffectedUnit> {
        self.affected_units
    }

    fn has_shared_object(&self, affected_unit: &AffectedUnit) -> bool {
        affected_unit
            .colliding_slots()
            .iter()
            .map(|colliding_slot| colliding_slot.slot_identity().object_identity())
            .any(|object_identity| self.object_identities.contains(&object_identity))
    }

    fn insert_unit(mut self, affected_unit: AffectedUnit) -> Self {
        let slot_identities = affected_unit
            .colliding_slots()
            .iter()
            .map(CollidingSlot::slot_identity);
        self.object_identities.extend(
            slot_identities
                .clone()
                .map(|slot_identity| slot_identity.object_identity()),
        );
        self.slot_identities.extend(slot_identities);
        self.affected_units.push(affected_unit);
        self
    }

    fn merge_island(mut self, island: Self) -> Self {
        if self.affected_units.is_empty() {
            return island;
        }
        self.object_identities.extend(island.object_identities);
        self.slot_identities.extend(island.slot_identities);
        self.affected_units.extend(island.affected_units);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use keybind_core_command_card::SlotName;

    mod fixture {
        use super::{AffectedUnit, CollidingSlot, ObjectIdentity, SlotIdentity, SlotName};

        pub(super) fn affected_unit_factory(
            unit_text: &'static str,
            slot_texts: &[&'static str],
        ) -> AffectedUnit {
            let colliding_slots = slot_texts
                .iter()
                .map(|slot_text| {
                    let command_identity = ObjectIdentity::new(slot_text);
                    let slot_identity = SlotIdentity::Command { command_identity };
                    CollidingSlot::from((slot_identity, SlotName::default(), 1))
                })
                .collect();
            AffectedUnit::from((ObjectIdentity::new(unit_text), unit_text, colliding_slots))
        }
    }

    #[test]
    fn units_without_a_shared_slot_are_in_islands_of_their_own() {
        let units = [
            fixture::affected_unit_factory("hfoo", &["AAAA", "BBBB"]),
            fixture::affected_unit_factory("hpea", &["CCCC", "DDDD"]),
        ];

        let islands = Island::compose_islands(units.clone().into_iter());

        let island_units = islands.into_iter().map(Island::affected_units);
        let expectation = units.map(|affected_unit| vec![affected_unit]);
        assert_eq!(Vec::from_iter(island_units), expectation);
    }

    #[test]
    fn a_unit_with_slots_of_two_islands_connects_them() {
        let units = [
            fixture::affected_unit_factory("hfoo", &["AAAA", "BBBB"]),
            fixture::affected_unit_factory("hpea", &["CCCC", "DDDD"]),
            fixture::affected_unit_factory("hkni", &["BBBB", "CCCC"]),
        ];

        let islands = Island::compose_islands(units.clone().into_iter());

        assert_eq!(islands.len(), 1);
        assert_eq!(islands[0].slot_identities().len(), 4);
        assert_eq!(islands[0].clone().affected_units(), units);
    }
}
