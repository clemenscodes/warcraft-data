mod disjoint_set;
mod evidence;
mod graph;

use crate::object_index::ObjectIndex;
use crate::tier::UnitTiers;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use evidence::TierEvidence;
use graph::TierGraph;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_upgrade::UnitSwap;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct VariantIndex {
    unit_tiers: Vec<UnitTiers>,
    positions: BTreeMap<ObjectIdentity, usize>,
}

impl Layer for VariantIndex {
    type Layer = DomainLayer;
}

impl ValueObject for VariantIndex {}

impl From<(&ObjectIndex, &[UnitTiers], &[UnitSwap])> for VariantIndex {
    fn from(
        (object_index, unit_tiers, unit_swaps): (&ObjectIndex, &[UnitTiers], &[UnitSwap]),
    ) -> Self {
        let tier_evidence = TierEvidence::from((object_index, unit_tiers, unit_swaps));
        let tier_graph = TierGraph::from(tier_evidence.unit_tiers());
        let unit_tiers = tier_graph.unit_tiers().to_vec();
        let positions = unit_tiers
            .iter()
            .enumerate()
            .flat_map(|(position, unit_tiers)| {
                let units = unit_tiers.units().iter();
                units.map(move |unit| (*unit, position))
            });
        let positions = positions.collect();
        Self {
            unit_tiers,
            positions,
        }
    }
}

impl VariantIndex {
    pub(crate) fn unit_tiers(&self) -> &[UnitTiers] {
        &self.unit_tiers
    }

    pub(crate) fn units(&self, unit: ObjectIdentity) -> &[ObjectIdentity] {
        let position = self.positions.get(&unit);
        position.map_or(&[], |position| self.unit_tiers[*position].units())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::object_index::tests::fixture::object_index_factory;

    #[test]
    fn a_unit_reaches_the_tiers_it_belongs_to() {
        let object_index = object_index_factory();
        let variant_index = VariantIndex::from((&object_index, &[][..], &[][..]));
        let [unit, soldier] = ["ucs2", "hfoo"].map(ObjectIdentity::new);

        let units = variant_index.units(unit);

        let expectation = ["ucs1", "ucs2", "ucs3"].map(ObjectIdentity::new);
        assert_eq!(units, expectation);
        assert!(variant_index.units(soldier).is_empty());
        assert_eq!(variant_index.unit_tiers().len(), 6);
    }
}
