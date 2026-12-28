mod cell;
pub mod group;
mod scope;

use crate::conflict::graph::ConflictGraph;
use crate::coordinate::Coordinate;
pub use cell::GridCell;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
use group::AssignmentGroup;
pub use scope::QueueScope;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct AssignmentQueue {
    content: keybind_core_conflict::queue::AssignmentQueue,
    graph: ConflictGraph,
    groups: Vec<AssignmentGroup>,
}

impl Layer for AssignmentQueue {
    type Layer = ApplicationLayer;
}

impl ReadModel for AssignmentQueue {}

impl From<ConflictGraph> for AssignmentQueue {
    fn from(graph: ConflictGraph) -> Self {
        Self::from((graph, QueueScope::default()))
    }
}

impl From<(ConflictGraph, QueueScope)> for AssignmentQueue {
    fn from((graph, queue_scope): (ConflictGraph, QueueScope)) -> Self {
        let core_graph = keybind_core_conflict::graph::ConflictGraph::from(graph.clone());
        let core_scope = keybind_core_conflict::queue::QueueScope::from(queue_scope);
        let content = keybind_core_conflict::queue::AssignmentQueue::from((core_graph, core_scope));
        let groups = content.groups().iter().map(AssignmentGroup::from).collect();
        Self {
            content,
            graph,
            groups,
        }
    }
}

impl AssignmentQueue {
    pub fn graph(&self) -> &ConflictGraph {
        &self.graph
    }

    pub fn groups(&self) -> &[AssignmentGroup] {
        &self.groups
    }

    pub fn coordinate(&self, node_index: usize) -> Coordinate {
        Coordinate::from(self.content.coordinate(node_index))
    }

    pub fn has_unresolved_slot(&self, node_index: usize) -> bool {
        self.content.has_unresolved_slot(node_index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command_card::GridRole;
    use crate::conflict::graph::tests::fixture::conflict_graph_factory;
    use group::GroupCause;

    #[test]
    fn the_loser_of_a_fight_moves_and_the_anchor_remains_in_the_cell() {
        let text = "[Adef]\nButtonpos=0,0\n[Abat]\nButtonpos=0,0\n";
        let conflict_graph = conflict_graph_factory(text);

        let assignment_queue = AssignmentQueue::from(conflict_graph.clone());

        let group = &assignment_queue.groups()[0];
        let coordinates = [0, 1].map(|node_index| assignment_queue.coordinate(node_index));
        assert_eq!(assignment_queue.graph(), &conflict_graph);
        assert_eq!(group.cause(), GroupCause::Fight);
        assert_eq!(group.cell().grid_role(), GridRole::MainCommand);
        assert_eq!(group.cell().coordinate(), Coordinate::default());
        assert_eq!(group.anchor_index(), 0);
        assert_eq!(group.mover_indexes(), [1]);
        assert_eq!(
            coordinates.map(|coordinate| coordinate.to_string()),
            ["0,0", "1,0"]
        );
        assert!(!assignment_queue.has_unresolved_slot(1));
    }
}
