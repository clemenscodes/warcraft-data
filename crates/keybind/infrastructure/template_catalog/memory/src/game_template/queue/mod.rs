#[cfg(test)]
mod tests {
    use crate::game_template::tests::fixture::{custom_keys_factory, game_factory};
    use keybind_application::command_card::GridRole;
    use keybind_application::conflict::graph::ConflictGraph;
    use keybind_application::conflict::graph::node::ConflictNode;
    use keybind_application::conflict::queue::AssignmentQueue;
    use keybind_application::conflict::queue::group::GroupCause;
    use keybind_application::slot::SlotIdentity;

    mod fixture {
        use super::*;

        pub(super) fn queue_factory() -> AssignmentQueue {
            let game = game_factory();
            let custom_keys = custom_keys_factory(&game, "");
            let graph = ConflictGraph::from((&game.catalog, &game.catalog_grids, &custom_keys));
            AssignmentQueue::from(graph)
        }
    }

    mod helper {
        use super::*;

        pub(super) fn count_carriers(graph: &ConflictGraph, slot: &str) -> usize {
            let mut nodes = graph.nodes().iter();
            let node = nodes.find(|node| {
                node.grid_role() == GridRole::MainCommand && node.slot_identity().text() == slot
            });
            node.map_or(0, |node| node.carriers().count())
        }

        pub(super) fn has_pinned_position(node: &ConflictNode) -> bool {
            match node.slot_identity() {
                SlotIdentity::Command { .. } => true,
                SlotIdentity::Ability { .. } | SlotIdentity::OffState { .. } => {
                    ["Aro1", "Aro2"].contains(&node.slot_identity().text())
                }
            }
        }
    }

    #[test]
    fn the_graph_of_the_game_has_a_node_for_every_slot_and_every_unit_as_a_carrier() {
        let queue = fixture::queue_factory();

        let graph = queue.graph();

        let carrier_counts = ["CmdStop", "AHhb", "ACvs"]
            .map(|slot| helper::count_carriers(graph, slot));
        assert!(graph.nodes().len() > 500);
        assert!(graph.count_edges() > 0);
        assert!(graph.select_collisions().count() > 18);
        assert!(carrier_counts[0] > 100);
        assert!(carrier_counts[1] < carrier_counts[0] / 10);
        assert!(carrier_counts[2] > 7);
    }

    #[test]
    fn the_anchor_of_a_group_has_the_cell_and_the_most_carriers() {
        let queue = fixture::queue_factory();

        let groups = queue.groups();

        let graph = queue.graph();
        assert!(!groups.is_empty());
        assert!(
            groups.iter().all(|group| {
                queue.coordinate(group.anchor_index()) == group.cell().coordinate()
            })
        );
        let mut fights = groups
            .iter()
            .filter(|group| !matches!(group.cause(), GroupCause::GapPull { .. }));
        assert!(fights.all(|group| {
            let indexes = [group.anchor_index()];
            let indexes = indexes.iter().chain(group.mover_indexes());
            let counts: Vec<_> = indexes
                .map(|node_index| graph.node(*node_index).carriers().count())
                .collect();
            counts.is_sorted_by(|count, next_count| count >= next_count)
        }));
    }

    #[test]
    fn every_mover_of_a_fight_is_a_neighbor_of_its_group_and_never_in_an_earlier_row() {
        let queue = fixture::queue_factory();
        let graph = queue.graph();

        let groups = queue.groups();

        let spill_anchors: Vec<_> = groups
            .iter()
            .filter(|group| matches!(group.cause(), GroupCause::Spill { .. }))
            .map(|group| group.anchor_index())
            .collect();
        let mut fights = groups
            .iter()
            .filter(|group| matches!(group.cause(), GroupCause::Fight));
        assert!(fights.all(|group| {
            let group_row = group.cell().coordinate().row();
            let mut movers = group.mover_indexes().iter();
            !group.mover_indexes().is_empty()
                && movers.all(|mover_index| {
                    let mut neighbors = graph.neighbor_indexes(*mover_index).iter();
                    let has_edge = neighbors.any(|neighbor_index| {
                        *neighbor_index == group.anchor_index()
                            || group.mover_indexes().contains(neighbor_index)
                    });
                    let mover_row = queue.coordinate(*mover_index).row();
                    has_edge && (spill_anchors.contains(mover_index) || mover_row >= group_row)
                })
        }));
    }

    #[test]
    fn the_groups_before_the_spill_have_the_order_of_the_cells() {
        let queue = fixture::queue_factory();

        let groups = queue.groups().iter();

        let cells: Vec<_> = groups
            .filter(|group| !matches!(group.cause(), GroupCause::Spill { .. }))
            .map(|group| {
                let coordinate = group.cell().coordinate();
                (coordinate.row(), coordinate.column())
            })
            .collect();
        let next_cells = cells.iter().skip(1);
        assert!(
            cells
                .iter()
                .zip(next_cells)
                .all(|(cell, next_cell)| cell <= next_cell)
        );
    }

    #[test]
    fn a_pinned_slot_and_an_unresolved_slot_never_leave_their_row() {
        let queue = fixture::queue_factory();

        let nodes = queue.graph().nodes();

        let command_count = nodes
            .iter()
            .filter(|node| helper::has_pinned_position(node))
            .count();
        assert!(command_count > 1);
        assert!(nodes.iter().enumerate().all(|(node_index, node)| {
            let coordinate = queue.coordinate(node_index);
            let has_unresolved_slot = queue.has_unresolved_slot(node_index);
            let has_pinned_position = helper::has_pinned_position(node);
            let is_command = matches!(node.slot_identity(), SlotIdentity::Command { .. });
            (!has_pinned_position || coordinate == node.coordinate())
                && (!is_command || !has_unresolved_slot)
                && (!has_unresolved_slot || coordinate.row() == node.coordinate().row())
        }));
    }

    #[test]
    fn a_gap_before_an_ability_never_moves_it() {
        let queue = fixture::queue_factory();
        let nodes = queue.graph().nodes().iter().enumerate();

        let mut gap_nodes = nodes.filter(|(_, node)| {
            node.slot_identity().text() == "Arav" && node.grid_role() == GridRole::MainCommand
        });

        assert!(gap_nodes.all(|(node_index, node)| {
            queue.coordinate(node_index).column() >= node.coordinate().column()
        }));
    }

    #[test]
    fn two_neighbors_with_several_carriers_never_share_a_cell() {
        let queue = fixture::queue_factory();
        let graph = queue.graph();

        let node_indexes = 0..graph.nodes().len();

        let mut candidates = node_indexes.filter(|node_index| {
            let carrier_count = graph.node(*node_index).carriers().count();
            carrier_count > 1 && !queue.has_unresolved_slot(*node_index)
        });
        assert!(candidates.all(|node_index| {
            let mut neighbors = graph.neighbor_indexes(node_index).iter().filter(|index| {
                let carrier_count = graph.node(**index).carriers().count();
                carrier_count > 1 && !queue.has_unresolved_slot(**index)
            });
            neighbors.all(|index| queue.coordinate(*index) != queue.coordinate(node_index))
        }));
    }
}
