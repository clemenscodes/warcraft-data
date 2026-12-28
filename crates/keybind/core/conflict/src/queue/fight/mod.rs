use crate::graph::ConflictGraph;
use crate::queue::cell::GridCell;
use crate::queue::group::{AssignmentGroup, GroupCause};
use crate::queue::scope::QueueScope;
use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::{Ordering, Reverse};
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(super) struct CellFight<'graph> {
    graph: &'graph ConflictGraph,
    scope: QueueScope,
    cell: GridCell,
}

impl Layer for CellFight<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for CellFight<'_> {}

impl CellFight<'_> {
    pub(super) fn resolve_groups(&self, node_indexes: &[usize]) -> Vec<AssignmentGroup> {
        let components = self.split_components(node_indexes);
        let groups = components
            .iter()
            .flat_map(|component| self.resolve_component(component));
        Vec::from_iter(groups)
    }

    fn split_components(&self, node_indexes: &[usize]) -> Vec<Vec<usize>> {
        let component_nodes = BTreeSet::from_iter(node_indexes.iter().copied());
        let mut component_indexes = BTreeSet::new();
        let mut components = Vec::new();
        for node_index in node_indexes {
            let mut component = Vec::new();
            let mut pending_indexes = vec![*node_index];
            while let Some(node_index) = pending_indexes.pop() {
                if component_indexes.insert(node_index) {
                    component.push(node_index);
                    let neighbors = component_nodes
                        .iter()
                        .filter(|neighbor_index| self.has_edge(node_index, **neighbor_index));
                    pending_indexes.extend(neighbors);
                }
            }
            components.push(component);
        }
        components
    }

    fn resolve_component(&self, component: &[usize]) -> Vec<AssignmentGroup> {
        let candidates = component
            .iter()
            .copied()
            .filter(|node_index| self.is_candidate(*node_index));
        let candidates = Vec::from_iter(candidates);
        let anchor = candidates
            .iter()
            .copied()
            .max_by(|left_index, right_index| self.compare_anchors(*left_index, *right_index));
        let Some(anchor_index) = anchor else {
            return Vec::new();
        };
        let movers = candidates
            .iter()
            .copied()
            .filter(|node_index| self.has_edge(anchor_index, *node_index));
        let mut mover_indexes = Vec::from_iter(movers);
        if mover_indexes.is_empty() {
            return Vec::new();
        }
        let remainder = component.iter().copied().filter(|node_index| {
            *node_index != anchor_index && !mover_indexes.contains(node_index)
        });
        let remainder = Vec::from_iter(remainder);
        mover_indexes.sort_by_key(|node_index| {
            let carrier_count = self.graph.node(*node_index).carriers().count();
            (Reverse(carrier_count), *node_index)
        });
        let group = AssignmentGroup::from((
            self.cell,
            anchor_index,
            mover_indexes,
            GroupCause::Fight,
        ));
        let mut groups = self.resolve_groups(&remainder);
        groups.insert(0, group);
        groups
    }

    fn has_edge(&self, node_index: usize, neighbor_index: usize) -> bool {
        let neighbor_indexes = self.graph.neighbor_indexes(node_index);
        neighbor_indexes.binary_search(&neighbor_index).is_ok()
    }

    fn is_candidate(&self, node_index: usize) -> bool {
        let node = self.graph.node(node_index);
        match self.scope {
            QueueScope::SharedSlots => {
                node.carriers().count() > 1 || node.slot_identity().has_pinned_position()
            }
            QueueScope::AllSlots => true,
        }
    }

    fn compare_anchors(&self, left_index: usize, right_index: usize) -> Ordering {
        let left_node = self.graph.node(left_index);
        let right_node = self.graph.node(right_index);
        let left_pin = left_node.slot_identity().has_pinned_position();
        let right_pin = right_node.slot_identity().has_pinned_position();
        let left_count = left_node.carriers().count();
        let right_count = right_node.carriers().count();
        let importance = left_pin
            .cmp(&right_pin)
            .then_with(|| left_count.cmp(&right_count));
        importance.then_with(|| {
            if left_count > 1 {
                return right_index.cmp(&left_index);
            }
            let left_rank = left_node.maybe_ability_rank().unwrap_or(usize::MAX);
            let right_rank = right_node.maybe_ability_rank().unwrap_or(usize::MAX);
            right_rank
                .cmp(&left_rank)
                .then_with(|| left_index.cmp(&right_index))
        })
    }
}

impl<'graph> From<(&'graph ConflictGraph, QueueScope, GridCell)> for CellFight<'graph> {
    fn from((graph, scope, cell): (&'graph ConflictGraph, QueueScope, GridCell)) -> Self {
        Self { graph, scope, cell }
    }
}
