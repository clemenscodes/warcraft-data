mod planned_move;
mod reason;
mod report;
mod unresolved_slot;

use crate::queue::AssignmentQueue;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use planned_move::PlannedMove;
pub use reason::MoveReason;
pub use report::PlanReport;
pub use unresolved_slot::UnresolvedSlot;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CascadePlan {
    moves: Vec<PlannedMove>,
    unresolved_slots: Vec<UnresolvedSlot>,
}

impl Layer for CascadePlan {
    type Layer = DomainLayer;
}

impl ValueObject for CascadePlan {}

impl CascadePlan {
    pub fn moves(&self) -> &[PlannedMove] {
        &self.moves
    }

    pub fn unresolved_slots(&self) -> &[UnresolvedSlot] {
        &self.unresolved_slots
    }
}

impl From<(Vec<PlannedMove>, Vec<UnresolvedSlot>)> for CascadePlan {
    fn from((moves, unresolved_slots): (Vec<PlannedMove>, Vec<UnresolvedSlot>)) -> Self {
        Self {
            moves,
            unresolved_slots,
        }
    }
}

impl From<&AssignmentQueue> for CascadePlan {
    fn from(queue: &AssignmentQueue) -> Self {
        let graph = queue.graph();
        let relocations = queue.groups().iter().flat_map(|group| {
            let node_indexes = group.relocated_indexes();
            node_indexes.map(move |node_index| (node_index, group))
        });
        let last_groups = BTreeMap::from_iter(relocations);
        let moves = last_groups
            .into_iter()
            .filter(|(node_index, _)| {
                let source = graph.node(*node_index).coordinate();
                !queue.has_unresolved_slot(*node_index) && queue.coordinate(*node_index) != source
            })
            .map(|(node_index, group)| {
                let node = graph.node(node_index);
                let target = queue.coordinate(node_index);
                let reason = MoveReason::from((graph, group, node_index));
                PlannedMove::from((node, target, reason))
            });
        let moves = Vec::from_iter(moves);
        let unresolved_indexes = queue.unresolved_indexes().iter();
        let unresolved_slots = unresolved_indexes.map(|node_index| {
            let node = graph.node(*node_index);
            let coordinate = queue.coordinate(*node_index);
            UnresolvedSlot::from((node, coordinate))
        });
        let unresolved_slots = Vec::from_iter(unresolved_slots);
        Self {
            moves,
            unresolved_slots,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::tests::fixture::card_factory;
    use crate::queue::tests::fixture::{full_card_factory, queue_factory};
    use alloc::string::ToString;
    use alloc::vec;
    use helper::move_texts;
    use keybind_core_slot::tests::fixture::{ability_factory, command_factory};

    mod helper {
        use crate::plan::CascadePlan;
        use alloc::format;
        use alloc::string::String;
        use alloc::vec::Vec;

        pub(super) fn move_texts(plan: &CascadePlan) -> Vec<String> {
            let texts = plan.moves().iter().map(|planned_move| {
                let slot_identity = planned_move.node_identity().slot_identity();
                let source = planned_move.source();
                let target = planned_move.target();
                let reason = planned_move.reason();
                format!("{slot_identity} {source} {target}: {reason}")
            });
            texts.collect()
        }
    }

    #[test]
    fn the_loser_of_a_fight_names_the_anchor_and_its_carriers() {
        let slots = ["AHhb", "AHds"].map(|text| (ability_factory(text), "0,0"));
        let queue = queue_factory(&[card_factory("Hpal", slots)]);

        let plan = CascadePlan::from(&queue);

        assert_eq!(
            move_texts(&plan),
            ["AHds 0,0 1,0: lost fight to AHhb (1 carriers)"]
        );
        assert_eq!(plan.moves()[0].carriers().count(), 1);
        assert!(plan.unresolved_slots().is_empty());
    }

    #[test]
    fn a_pull_into_a_gap_names_its_source() {
        let slots = ["Aaaa", "Abbb"].map(|text| (ability_factory(text), "0,0"));
        let gap_slot = (ability_factory("Accc"), "2,0");
        let queue = queue_factory(&[
            card_factory("Hpal", [slots[0], slots[1]]),
            card_factory("Hamg", [slots[0]]),
            card_factory("Hmkg", [slots[1], gap_slot]),
            card_factory("Hblm", [gap_slot]),
        ]);

        let plan = CascadePlan::from(&queue);

        let move_texts = move_texts(&plan);
        assert_eq!(
            move_texts,
            [
                "Abbb 0,0 1,0: lost fight to Aaaa (2 carriers)",
                "Accc 2,0 0,0: gap-pulled from (2,0)",
            ]
        );
    }

    #[test]
    fn a_spill_within_a_row_is_a_pull_and_a_spill_into_another_row_is_a_spill() {
        let slot_identities = ["AHds", "AHhb"].map(ability_factory);
        let queues = ["1,2", "1,1"]
            .map(|text| queue_factory(&[full_card_factory("Hpal", text, slot_identities)]));

        let plans = queues.map(|queue| CascadePlan::from(&queue));

        assert_eq!(
            plans.map(|plan| move_texts(&plan)),
            [
                ["AHhb 3,2 1,2: gap-pulled from (3,2)"],
                ["AHhb 3,2 1,1: spilled from stuck cell (3,2)"],
            ]
        );
    }

    #[test]
    fn both_slots_of_a_swap_name_each_other() {
        let spill_slot = ability_factory("AHhb");
        let mut card = full_card_factory("Hpal", "1,2", [spill_slot; 2]);
        card.extend(card_factory("Hpal", [(ability_factory("AHad"), "1,2")]));
        let anchor_slots = [(command_factory("CmdBuildOrc"), "3,2"), (spill_slot, "3,2")];
        let queue = queue_factory(&[card, card_factory("Hamg", anchor_slots)]);

        let plan = CascadePlan::from(&queue);

        assert_eq!(
            move_texts(&plan),
            [
                "AHad 1,2 3,2: swapped with AHhb",
                "AHhb 3,2 1,2: swapped with AHad",
            ]
        );
    }

    #[test]
    fn a_slot_without_a_cell_is_unresolved_in_its_last_cell() {
        let slot_identities = ["AHds", "AHhb"].map(ability_factory);
        let queue = queue_factory(&[full_card_factory("Hpal", "", slot_identities)]);

        let plan = CascadePlan::from(&queue);

        let unresolved_slot = &plan.unresolved_slots()[0];
        let slot_identity = unresolved_slot.node_identity().slot_identity();
        assert!(plan.moves().is_empty());
        assert_eq!(slot_identity, ability_factory("AHhb"));
        assert_eq!(unresolved_slot.coordinate().to_string(), "3,2");
        assert_eq!(unresolved_slot.carriers().count(), 1);
    }

    #[test]
    fn two_moves_of_a_slot_add_up_from_the_source_of_the_first_to_the_target_of_the_last() {
        let slots = ["AHhb", "AHds"].map(|text| (ability_factory(text), "0,0"));
        let incumbent_slots = ["AHad", "AHds"].map(|text| (ability_factory(text), "1,0"));
        let plans = [slots, incumbent_slots].map(|slots| {
            let queue = queue_factory(&[card_factory("Hpal", slots)]);
            CascadePlan::from(&queue)
        });

        let planned_move = plans[0].moves()[0]
            .clone()
            .append_move(plans[1].moves()[0].clone());

        let plan = CascadePlan::from((vec![planned_move], Vec::new()));
        assert_eq!(
            move_texts(&plan),
            ["AHds 0,0 2,0: lost fight to AHad (1 carriers)"]
        );
    }
}
