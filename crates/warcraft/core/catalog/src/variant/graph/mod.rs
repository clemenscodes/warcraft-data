use super::disjoint_set::DisjointSets;
use crate::tier::UnitTiers;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct TierGraph {
    unit_tiers: Vec<UnitTiers>,
}

impl Layer for TierGraph {
    type Layer = DomainLayer;
}

impl ValueObject for TierGraph {}

impl From<&[UnitTiers]> for TierGraph {
    fn from(unit_tiers: &[UnitTiers]) -> Self {
        let unit_ranks = Self::compute_ranks(unit_tiers);
        let disjoint_sets = unit_tiers
            .iter()
            .flat_map(|unit_tiers| unit_tiers.units().windows(2))
            .fold(DisjointSets::default(), |disjoint_sets, units| {
                disjoint_sets.join_units(units[0], units[1])
            });
        let mut unit_sets: BTreeMap<ObjectIdentity, Vec<ObjectIdentity>> = BTreeMap::new();
        for unit in unit_ranks.keys().copied() {
            let root = disjoint_sets.resolve_root(unit);
            unit_sets.entry(root).or_default().push(unit);
        }
        let unit_tiers = unit_sets.into_values().map(|mut units| {
            units.sort_by_key(|unit| unit_ranks.get(unit));
            UnitTiers::from(units)
        });
        let mut unit_tiers: Vec<UnitTiers> = unit_tiers.collect();
        unit_tiers.sort_by_key(UnitTiers::maybe_strongest_unit);
        Self { unit_tiers }
    }
}

impl TierGraph {
    pub(crate) fn unit_tiers(&self) -> &[UnitTiers] {
        &self.unit_tiers
    }

    fn compute_ranks(unit_tiers: &[UnitTiers]) -> BTreeMap<ObjectIdentity, usize> {
        let units = unit_tiers.iter().flat_map(UnitTiers::units);
        let mut unit_ranks: BTreeMap<ObjectIdentity, usize> = units
            .map(|unit| (*unit, 0))
            .collect();
        for _ in 0..unit_ranks.len() {
            for unit_tiers in unit_tiers {
                let mut minimum_rank = 0;
                for unit in unit_tiers.units() {
                    let unit_rank = unit_ranks.entry(*unit).or_default();
                    *unit_rank = minimum_rank.max(*unit_rank);
                    minimum_rank = *unit_rank + 1;
                }
            }
        }
        unit_ranks
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod fixture {
        use super::*;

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
    fn the_tiers_of_one_unit_remain_in_their_order() {
        let unit_tiers = [fixture::unit_tiers_factory(&["osw1", "osw2", "osw3"])];

        let tier_graph = TierGraph::from(&unit_tiers[..]);

        assert_eq!(tier_graph.unit_tiers(), unit_tiers);
    }

    #[test]
    fn tiers_that_overlap_become_the_tiers_of_one_unit() {
        let unit_tiers = [
            &["nqb1", "nqb2", "nqb3"][..],
            &["nqb1", "nqb2", "nqb3", "nqb4"][..],
        ]
        .map(fixture::unit_tiers_factory);

        let tier_graph = TierGraph::from(&unit_tiers[..]);

        assert_eq!(tier_graph.unit_tiers(), &unit_tiers[1..]);
    }

    #[test]
    fn independent_tiers_remain_apart_in_the_order_of_their_strongest_units() {
        let unit_tiers = [&["ohun", "otbk"][..], &["hmtt", "hrtt"][..]]
            .map(fixture::unit_tiers_factory);

        let tier_graph = TierGraph::from(&unit_tiers[..]);

        let expectation = [&["hmtt", "hrtt"][..], &["ohun", "otbk"][..]]
            .map(fixture::unit_tiers_factory);
        assert_eq!(tier_graph.unit_tiers(), expectation);
    }

    #[test]
    fn tiers_in_a_circle_come_to_an_end() {
        let unit_tiers = [&["osw1", "osw2"][..], &["osw2", "osw1"][..]]
            .map(fixture::unit_tiers_factory);

        let tier_graph = TierGraph::from(&unit_tiers[..]);

        assert_eq!(tier_graph.unit_tiers().len(), 1);
    }
}
