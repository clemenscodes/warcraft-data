use alloc::collections::BTreeMap;
use core::iter;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct DisjointSets {
    parents: BTreeMap<ObjectIdentity, ObjectIdentity>,
}

impl Layer for DisjointSets {
    type Layer = DomainLayer;
}

impl ValueObject for DisjointSets {}

impl DisjointSets {
    pub(crate) fn resolve_root(&self, unit: ObjectIdentity) -> ObjectIdentity {
        let ancestors = iter::successors(Some(unit), |unit| self.parents.get(unit).copied());
        ancestors.last().unwrap_or(unit)
    }

    pub(crate) fn join_units(self, unit: ObjectIdentity, counterpart: ObjectIdentity) -> Self {
        let unit_root = self.resolve_root(unit);
        let counterpart_root = self.resolve_root(counterpart);
        let mut parents = self.parents;
        if unit_root != counterpart_root {
            parents.insert(unit_root, counterpart_root);
        }
        Self { parents }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn units_nobody_joined_are_in_sets_of_their_own() {
        let disjoint_sets = DisjointSets::default();
        let units = ["osw1", "osw2"].map(ObjectIdentity::new);

        let roots = units.map(|unit| disjoint_sets.resolve_root(unit));

        assert_eq!(roots, units);
    }

    #[test]
    fn a_join_connects_every_unit_of_both_sets() {
        let [unit, counterpart, successor, soldier] = ["osw1", "osw2", "osw3", "hfoo"]
            .map(ObjectIdentity::new);

        let disjoint_sets = DisjointSets::default()
            .join_units(unit, counterpart)
            .join_units(counterpart, successor)
            .join_units(unit, successor);

        let root = disjoint_sets.resolve_root(unit);
        assert_eq!(disjoint_sets.resolve_root(successor), root);
        assert_ne!(disjoint_sets.resolve_root(soldier), root);
    }
}
