use crate::object_index::ObjectIndex;
use alloc::collections::BTreeMap;
use core::iter;
use domain_driven_design_application::entity::Entity;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_unit::{UnitDefinition, UnitKind};

const MAXIMUM_CHAIN_LENGTH: usize = 18;
const GOLD_COST_WEIGHT: u32 = 1000;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct StructureRanks {
    ranks: BTreeMap<ObjectIdentity, u32>,
}

impl Layer for StructureRanks {
    type Layer = DomainLayer;
}

impl ValueObject for StructureRanks {}

impl From<&ObjectIndex> for StructureRanks {
    fn from(object_index: &ObjectIndex) -> Self {
        let mut gold_costs: BTreeMap<ObjectIdentity, u32> = BTreeMap::new();
        let mut predecessors: BTreeMap<ObjectIdentity, ObjectIdentity> = BTreeMap::new();
        let structures = object_index
            .unit_objects()
            .filter(|(_, unit)| unit.kind() == UnitKind::Structure);
        for (object, unit) in structures {
            let structure = *object.identity();
            gold_costs.insert(structure, unit.gold_cost());
            let successors = unit.researches().iter().filter(|research| {
                let successor = object_index.maybe_unit(**research);
                successor.map(UnitDefinition::kind) == Some(UnitKind::Structure)
            });
            predecessors.extend(successors.map(|successor| (*successor, structure)));
        }
        let ranks = gold_costs.keys().map(|structure| {
            let chain = iter::successors(Some(structure), |structure| predecessors.get(structure))
                .take(MAXIMUM_CHAIN_LENGTH);
            let base_rank = chain
                .clone()
                .last()
                .and_then(|base| gold_costs.get(base))
                .map_or(0, |gold_cost| gold_cost.saturating_mul(GOLD_COST_WEIGHT));
            let rank = chain
                .skip(1)
                .fold(base_rank, |rank, _| rank.saturating_add(1));
            (*structure, rank)
        });
        Self {
            ranks: ranks.collect(),
        }
    }
}

impl StructureRanks {
    pub(crate) fn maybe_rank(&self, structure: ObjectIdentity) -> Option<u32> {
        self.ranks.get(&structure).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::object_index::tests::fixture::object_index_factory;
    use alloc::vec;
    use warcraft_core_object::{Object, ObjectBlueprint, ObjectDefinition};
    use warcraft_core_unit::UnitBlueprint;

    mod fixture {
        use super::*;

        pub(super) fn structure_factory(
            (text, gold_cost, successor): (&'static str, u32, &'static str),
        ) -> Object {
            let unit = UnitDefinition::from(UnitBlueprint {
                kind: UnitKind::Structure,
                gold_cost,
                researches: vec![ObjectIdentity::new(successor)],
                ..UnitBlueprint::default()
            });
            Object::from(ObjectBlueprint {
                identity: ObjectIdentity::new(text),
                definition: ObjectDefinition::from(unit),
                ..ObjectBlueprint::default()
            })
        }
    }

    #[test]
    fn a_chain_has_the_gold_cost_of_its_base_and_the_order_of_its_steps() {
        let structures = [
            ("htow", 100, "hkee"),
            ("hkee", 200, "hcas"),
            ("hcas", 300, "Rhde"),
        ];
        let objects = structures.map(fixture::structure_factory);
        let object_index = ObjectIndex::from(objects.to_vec());

        let structure_ranks = StructureRanks::from(&object_index);

        let ranks = ["htow", "hkee", "hcas"]
            .map(ObjectIdentity::new)
            .map(|structure| structure_ranks.maybe_rank(structure));
        assert_eq!(ranks, [Some(100000), Some(100001), Some(100002)]);
    }

    #[test]
    fn an_independent_structure_has_the_rank_of_its_own_gold_cost() {
        let object = fixture::structure_factory(("hhou", 80, "Rhde"));
        let object_index = ObjectIndex::from(vec![object]);

        let structure_ranks = StructureRanks::from(&object_index);

        let rank = structure_ranks.maybe_rank(ObjectIdentity::new("hhou"));
        assert_eq!(rank, Some(80000));
    }

    #[test]
    fn structures_in_a_circle_come_to_an_end() {
        let objects = [("htow", 100, "hkee"), ("hkee", 200, "htow")]
            .map(fixture::structure_factory);
        let object_index = ObjectIndex::from(objects.to_vec());

        let structure_ranks = StructureRanks::from(&object_index);

        let rank = structure_ranks.maybe_rank(ObjectIdentity::new("htow"));
        assert_eq!(rank, Some(200017));
    }

    #[test]
    fn a_unit_that_is_no_structure_has_no_rank() {
        let object_index = object_index_factory();

        let structure_ranks = StructureRanks::from(&object_index);

        assert_eq!(
            structure_ranks.maybe_rank(ObjectIdentity::new("hfoo")),
            None
        );
        assert!(
            structure_ranks
                .maybe_rank(ObjectIdentity::new("hbar"))
                .is_some()
        );
    }
}
