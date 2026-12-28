mod assignment;
mod cell;
mod fight;
mod gap;
pub mod group;
mod report;
mod scope;
mod spill;

use crate::graph::ConflictGraph;
use alloc::collections::BTreeSet;
use assignment::Assignment;
pub use cell::GridCell;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use group::AssignmentGroup;
use keybind_core_grid::Coordinate;
pub use report::QueueReport;
pub use scope::QueueScope;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct AssignmentQueue {
    graph: ConflictGraph,
    assignment: Assignment,
}

impl Layer for AssignmentQueue {
    type Layer = DomainLayer;
}

impl ValueObject for AssignmentQueue {}

impl AssignmentQueue {
    pub fn graph(&self) -> &ConflictGraph {
        &self.graph
    }

    pub fn groups(&self) -> &[AssignmentGroup] {
        self.assignment.groups()
    }

    pub fn count_movers(&self) -> usize {
        let mover_counts = self
            .groups()
            .iter()
            .map(|group| group.mover_indexes().len());
        mover_counts.sum()
    }

    pub fn coordinate(&self, node_index: usize) -> Coordinate {
        self.assignment.coordinate(node_index)
    }

    pub fn unresolved_indexes(&self) -> &BTreeSet<usize> {
        self.assignment.unresolved_indexes()
    }

    pub fn has_unresolved_slot(&self, node_index: usize) -> bool {
        self.assignment.has_unresolved_slot(node_index)
    }
}

impl From<ConflictGraph> for AssignmentQueue {
    fn from(graph: ConflictGraph) -> Self {
        let scope = QueueScope::default();
        Self::from((graph, scope))
    }
}

impl From<(ConflictGraph, QueueScope)> for AssignmentQueue {
    fn from((graph, scope): (ConflictGraph, QueueScope)) -> Self {
        let assignment = Assignment::from((&graph, scope));
        Self { graph, assignment }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::graph::tests::fixture::card_factory;
    use alloc::vec::Vec;
    use helper::{coordinate_text, group_texts};
    use keybind_core_slot::SlotIdentity;
    use keybind_core_slot::tests::fixture::{ability_factory, command_factory};

    pub(crate) mod fixture {
        use crate::graph::ConflictGraph;
        use crate::graph::card::CarrierSlot;
        use crate::graph::tests::fixture::card_factory;
        use crate::queue::{AssignmentQueue, QueueScope};
        use alloc::string::ToString;
        use alloc::vec::Vec;
        use keybind_core_slot::SlotIdentity;
        use keybind_core_slot::tests::fixture::command_factory;

        const COMMAND_TEXTS: [(&str, &str); 11] = [
            ("CmdMove", "0,0"),
            ("CmdStop", "1,0"),
            ("CmdHoldPos", "2,0"),
            ("CmdAttack", "3,0"),
            ("CmdPatrol", "0,1"),
            ("CmdRally", "1,1"),
            ("CmdBuild", "2,1"),
            ("CmdBuildHuman", "3,1"),
            ("CmdSelectSkill", "0,2"),
            ("CmdCancel", "1,2"),
            ("CmdCancelBuild", "2,2"),
        ];

        pub(crate) fn queue_factory(cards: &[Vec<CarrierSlot>]) -> AssignmentQueue {
            let graph = ConflictGraph::from_iter(cards.concat());
            AssignmentQueue::from((graph, QueueScope::AllSlots))
        }

        pub(crate) fn full_card_factory(
            carrier: &'static str,
            empty_text: &str,
            slot_identities: [SlotIdentity; 2],
        ) -> Vec<CarrierSlot> {
            let commands = COMMAND_TEXTS
                .map(|(command_text, text)| (command_factory(command_text), text));
            let mut card = card_factory(carrier, commands);
            card.retain(|carrier_slot| carrier_slot.coordinate.to_string() != empty_text);
            let node_slots = slot_identities.map(|slot_identity| (slot_identity, "3,2"));
            card.extend(card_factory(carrier, node_slots));
            card
        }
    }

    mod helper {
        use crate::graph::node::NodeIdentity;
        use crate::queue::AssignmentQueue;
        use alloc::format;
        use alloc::string::String;
        use alloc::string::ToString;
        use alloc::vec::Vec;
        use keybind_core_command_card::GridRole;
        use keybind_core_slot::SlotIdentity;

        pub(super) fn coordinate_text(
            queue: &AssignmentQueue,
            slot_identity: SlotIdentity,
        ) -> String {
            let node_identity = NodeIdentity::from((slot_identity, GridRole::MainCommand));
            let node_index = queue.graph().maybe_node_index(node_identity).unwrap();
            queue.coordinate(node_index).to_string()
        }

        pub(super) fn group_texts(queue: &AssignmentQueue) -> Vec<String> {
            let node_text = |node_index: usize| queue.graph().node(node_index).slot_identity();
            let texts = queue.groups().iter().map(|group| {
                let cause = group.cause();
                let coordinate = group.cell().coordinate();
                let anchor = node_text(group.anchor_index());
                let movers = group.mover_indexes().iter();
                let mover_texts = movers.map(|mover_index| node_text(*mover_index).to_string());
                let mover_text = Vec::from_iter(mover_texts).join(" ");
                format!("{cause} {coordinate} {anchor}: {mover_text}")
            });
            texts.collect()
        }
    }

    #[test]
    fn a_card_without_a_collision_has_an_empty_queue() {
        let card = card_factory(
            "Hpal",
            [
                (ability_factory("AHad"), "3,2"),
                (ability_factory("AHhb"), "0,2"),
            ],
        );

        let queue = fixture::queue_factory(&[card]);

        assert!(queue.groups().is_empty());
        assert_eq!(queue.count_movers(), 0);
        assert_eq!(coordinate_text(&queue, ability_factory("AHad")), "3,2");
    }

    #[test]
    fn the_abilities_of_a_single_cell_spread_over_the_cells_to_the_right() {
        let slots = ["AHhb", "AHds", "AHad", "AHre"].map(|text| (ability_factory(text), "1,1"));
        let card = card_factory("Hpal", slots);

        let queue = fixture::queue_factory(&[card]);

        assert_eq!(
            group_texts(&queue),
            [
                "fight 1,1 AHhb: AHad AHds AHre",
                "fight 2,1 AHds: AHad AHre",
                "fight 3,1 AHad: AHre",
            ]
        );
        assert_eq!(queue.count_movers(), 6);
        assert_eq!(coordinate_text(&queue, ability_factory("AHre")), "0,2");
        assert!(queue.unresolved_indexes().is_empty());
    }

    #[test]
    fn slots_of_a_single_carrier_fight_only_in_the_scope_of_all_slots() {
        let slots = ["AHhb", "AHds"].map(|text| (ability_factory(text), "0,0"));
        let graph = ConflictGraph::from_iter(card_factory("Hpal", slots));

        let queues = [
            AssignmentQueue::from(graph.clone()),
            AssignmentQueue::from((graph, QueueScope::AllSlots)),
        ];

        let group_counts = queues.map(|queue| queue.groups().len());
        assert_eq!(group_counts, [0, 1]);
    }

    #[test]
    fn a_pinned_slot_wins_against_an_ability_of_more_carriers() {
        let ability = ability_factory("AHhb");
        let command = command_factory("CmdStop");
        let cards = [
            card_factory("Hpal", [(ability, "0,0"), (command, "0,0")]),
            card_factory("Hamg", [(ability, "0,0")]),
        ];

        let queue = fixture::queue_factory(&cards);

        assert_eq!(group_texts(&queue), ["fight 0,0 CmdStop: AHhb"]);
    }

    #[test]
    fn the_ability_of_more_carriers_wins() {
        let ability = ability_factory("AHhb");
        let cards = [
            card_factory("Hpal", [(ability_factory("AHad"), "0,0"), (ability, "0,0")]),
            card_factory("Hamg", [(ability, "0,0")]),
        ];

        let queue = fixture::queue_factory(&cards);

        assert_eq!(group_texts(&queue), ["fight 0,0 AHhb: AHad"]);
    }

    #[test]
    fn the_first_of_two_abilities_of_the_same_carriers_wins() {
        let slots = ["AHhb", "AHad"].map(|text| (ability_factory(text), "0,0"));
        let cards = [card_factory("Hpal", slots), card_factory("Hamg", slots)];

        let graph = ConflictGraph::from_iter(cards.concat());
        let queue = AssignmentQueue::from(graph);

        assert_eq!(group_texts(&queue), ["fight 0,0 AHad: AHhb"]);
    }

    #[test]
    fn the_last_of_two_abilities_of_a_single_carrier_without_a_rank_wins() {
        let slots = ["AHhb", "AHad"].map(|text| (ability_factory(text), "0,0"));
        let mut card = card_factory("Hpal", slots);
        for carrier_slot in &mut card {
            carrier_slot.ability_rank = None;
        }

        let queue = fixture::queue_factory(&[card]);

        assert_eq!(group_texts(&queue), ["fight 0,0 AHhb: AHad"]);
    }

    #[test]
    fn an_ability_without_an_edge_to_the_anchor_remains_in_its_cell() {
        let mover_slot = ability_factory("Adis");
        let cards = [
            card_factory(
                "Hpal",
                [(ability_factory("Aabm"), "0,0"), (mover_slot, "0,0")],
            ),
            card_factory("Hamg", [(ability_factory("Aabm"), "0,0")]),
            card_factory(
                "hfoo",
                [(mover_slot, "0,0"), (ability_factory("AOwk"), "0,0")],
            ),
        ];

        let queue = fixture::queue_factory(&cards);

        assert_eq!(group_texts(&queue), ["fight 0,0 Aabm: Adis"]);
        assert_eq!(coordinate_text(&queue, ability_factory("AOwk")), "0,0");
        assert_eq!(coordinate_text(&queue, mover_slot), "1,0");
    }

    #[test]
    fn the_slots_without_an_edge_to_the_anchor_fight_among_themselves() {
        let slots = ["Aaaa", "Abbb", "Accc", "Addd"].map(ability_factory);
        let slots = slots.map(|slot_identity| (slot_identity, "0,0"));
        let cards = [
            card_factory("Hpal", [slots[0], slots[1]]),
            card_factory("Hamg", [slots[0]]),
            card_factory("Hmkg", [slots[0]]),
            card_factory("Hblm", [slots[1], slots[2]]),
            card_factory("Obla", [slots[2], slots[3]]),
        ];

        let queue = fixture::queue_factory(&cards);

        assert_eq!(
            group_texts(&queue),
            ["fight 0,0 Aaaa: Abbb", "fight 0,0 Accc: Addd"]
        );
    }

    #[test]
    fn a_gap_that_a_fight_leaves_is_pulled_shut() {
        let cards = [
            card_factory(
                "Hpal",
                [
                    (ability_factory("Aaaa"), "0,0"),
                    (ability_factory("Abbb"), "0,0"),
                ],
            ),
            card_factory("Hamg", [(ability_factory("Aaaa"), "0,0")]),
            card_factory(
                "Hmkg",
                [
                    (ability_factory("Abbb"), "0,0"),
                    (ability_factory("Accc"), "2,0"),
                ],
            ),
            card_factory("Hblm", [(ability_factory("Accc"), "2,0")]),
        ];

        let queue = fixture::queue_factory(&cards);

        assert_eq!(
            group_texts(&queue),
            ["fight 0,0 Aaaa: Abbb", "gap-pull 0,0 Accc: "]
        );
        assert_eq!(coordinate_text(&queue, ability_factory("Accc")), "0,0");
    }

    #[test]
    fn an_original_gap_remains() {
        let ability = ability_factory("Arav");
        let card = card_factory("edot", [(ability, "2,2")]);

        let queue = fixture::queue_factory(&[card]);

        assert!(queue.groups().is_empty());
        assert_eq!(coordinate_text(&queue, ability), "2,2");
    }

    #[test]
    fn a_pinned_slot_closes_no_gap() {
        let cards = [
            card_factory(
                "Hpal",
                [
                    (ability_factory("Aaaa"), "0,0"),
                    (command_factory("CmdMove"), "0,0"),
                ],
            ),
            card_factory(
                "Hamg",
                [
                    (ability_factory("Aaaa"), "0,0"),
                    (command_factory("CmdStop"), "1,0"),
                ],
            ),
        ];

        let queue = fixture::queue_factory(&cards);

        assert_eq!(
            group_texts(&queue),
            ["fight 0,0 CmdMove: Aaaa", "fight 1,0 CmdStop: Aaaa"]
        );
        assert_eq!(coordinate_text(&queue, command_factory("CmdStop")), "1,0");
    }

    #[test]
    fn a_slot_without_a_cell_to_the_right_spills_into_an_empty_cell_of_its_row() {
        let slot_identities = ["AHds", "AHhb"].map(ability_factory);
        let card = fixture::full_card_factory("Hpal", "1,2", slot_identities);

        let queue = fixture::queue_factory(&[card]);

        assert_eq!(
            group_texts(&queue),
            ["fight 3,2 AHds: AHhb", "spill 1,2 AHhb: "]
        );
        assert!(queue.unresolved_indexes().is_empty());
    }

    #[test]
    fn a_slot_without_a_cell_in_its_row_spills_into_the_nearest_row() {
        let slot_identities = ["AHds", "AHhb"].map(ability_factory);
        let cards = ["0,0", "1,1"]
            .map(|text| fixture::full_card_factory("Hpal", text, slot_identities));

        let queues = cards.map(|card| fixture::queue_factory(&[card]));

        let coordinate_texts = queues.map(|queue| coordinate_text(&queue, ability_factory("AHhb")));
        assert_eq!(coordinate_texts, ["0,0", "1,1"]);
    }

    #[test]
    fn a_slot_without_any_cell_is_unresolved() {
        let slot_identities: [SlotIdentity; 2] = ["AHds", "AHhb"].map(ability_factory);
        let card = fixture::full_card_factory("Hpal", "", slot_identities);

        let queue = fixture::queue_factory(&[card]);

        let unresolved_indexes = Vec::from_iter(queue.unresolved_indexes().iter().copied());
        let unresolved_index = unresolved_indexes[0];
        let node = queue.graph().node(unresolved_index);
        assert_eq!(unresolved_indexes.len(), 1);
        assert_eq!(node.slot_identity(), ability_factory("AHhb"));
        assert!(queue.has_unresolved_slot(unresolved_index));
        assert_eq!(queue.coordinate(unresolved_index), node.coordinate());
    }

    #[test]
    fn a_slot_swaps_its_cell_with_the_ability_in_the_cell_it_spills_into() {
        let incumbent_slot = ability_factory("AHad");
        let spill_slot = ability_factory("AHhb");
        let mut card = fixture::full_card_factory("Hpal", "1,2", [spill_slot; 2]);
        card.extend(card_factory("Hpal", [(incumbent_slot, "1,2")]));
        let anchor_card = card_factory(
            "Hamg",
            [(command_factory("CmdBuildOrc"), "3,2"), (spill_slot, "3,2")],
        );

        let queue = fixture::queue_factory(&[card, anchor_card]);

        assert_eq!(
            group_texts(&queue),
            ["fight 3,2 CmdBuildOrc: AHhb", "spill 1,2 AHhb: AHad"]
        );
        assert_eq!(coordinate_text(&queue, incumbent_slot), "3,2");
        assert_eq!(coordinate_text(&queue, spill_slot), "1,2");
    }

    #[test]
    fn a_swap_that_collides_with_a_neighbor_is_no_way_out() {
        let slot_identities = ["AHds", "AHhb"].map(ability_factory);
        let mut card = fixture::full_card_factory("Hpal", "1,2", slot_identities);
        card.extend(card_factory("Hpal", [(ability_factory("AHad"), "1,2")]));

        let queue = fixture::queue_factory(&[card]);

        assert_eq!(coordinate_text(&queue, ability_factory("AHad")), "1,2");
        assert_eq!(queue.unresolved_indexes().len(), 1);
    }

    #[test]
    fn the_slot_of_more_carriers_spills_before_the_slot_of_a_single_carrier() {
        let spill_slot = ability_factory("AHhb");
        let unresolved_slot = ability_factory("AHad");
        let mut card = fixture::full_card_factory("Hpal", "1,2", [unresolved_slot; 2]);
        card.extend(card_factory(
            "Hpal",
            [(command_factory("CmdBuildOrc"), "3,2"), (spill_slot, "3,2")],
        ));
        let carrier_card = card_factory("Huth", [(spill_slot, "3,2")]);

        let queue = fixture::queue_factory(&[card, carrier_card]);

        assert_eq!(coordinate_text(&queue, spill_slot), "1,2");
        assert_eq!(coordinate_text(&queue, unresolved_slot), "3,2");
        assert_eq!(queue.unresolved_indexes().len(), 1);
    }
}
