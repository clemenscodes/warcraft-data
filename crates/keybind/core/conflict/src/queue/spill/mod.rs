mod target;

use crate::graph::ConflictGraph;
use crate::queue::assignment::Assignment;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_grid::Coordinate;
use keybind_core_layout::GridLayout;
pub(super) use target::SpillTarget;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(super) struct NodeSpill<'graph> {
    graph: &'graph ConflictGraph,
    assignment: &'graph Assignment,
    node_index: usize,
}

impl Layer for NodeSpill<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for NodeSpill<'_> {}

impl NodeSpill<'_> {
    pub(super) fn maybe_target(&self) -> Option<SpillTarget> {
        let source = self.source();
        let targets = GridLayout::coordinates()
            .filter(|coordinate| *coordinate != source)
            .map(|coordinate| self.compute_target(coordinate))
            .filter(|target| self.has_free_swap(target));
        targets.min_by_key(|target| {
            let coordinate = target.coordinate();
            let row_index = u8::from(coordinate.row());
            let column_index = u8::from(coordinate.column());
            let row_distance = row_index.abs_diff(u8::from(source.row()));
            let column_distance = column_index.abs_diff(u8::from(source.column()));
            let incumbent_count = target.incumbent_indexes().len();
            (row_distance, row_index, incumbent_count, column_distance)
        })
    }

    fn source(&self) -> Coordinate {
        self.assignment.coordinate(self.node_index)
    }

    fn compute_target(&self, coordinate: Coordinate) -> SpillTarget {
        let neighbors = self.graph.neighbor_indexes(self.node_index).iter().copied();
        let incumbents = neighbors
            .filter(|neighbor_index| self.assignment.coordinate(*neighbor_index) == coordinate);
        let incumbent_indexes = Vec::from_iter(incumbents);
        SpillTarget::from((coordinate, incumbent_indexes))
    }

    fn has_free_swap(&self, target: &SpillTarget) -> bool {
        let source = self.source();
        target.incumbent_indexes().iter().all(|incumbent_index| {
            let incumbent = self.graph.node(*incumbent_index);
            let neighbors = self.graph.neighbor_indexes(*incumbent_index);
            !self.assignment.has_unresolved_slot(*incumbent_index)
                && !incumbent.slot_identity().has_pinned_position()
                && !neighbors.iter().any(|neighbor_index| {
                    *neighbor_index != self.node_index
                        && self.assignment.coordinate(*neighbor_index) == source
                })
        })
    }
}

impl<'graph> From<(&'graph ConflictGraph, &'graph Assignment, usize)> for NodeSpill<'graph> {
    fn from(
        (graph, assignment, node_index): (&'graph ConflictGraph, &'graph Assignment, usize),
    ) -> Self {
        Self {
            graph,
            assignment,
            node_index,
        }
    }
}
