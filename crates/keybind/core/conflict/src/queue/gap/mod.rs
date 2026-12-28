use crate::graph::ConflictGraph;
use crate::graph::card::CarrierCard;
use crate::graph::node::ConflictNode;
use crate::queue::assignment::Assignment;
use crate::queue::cell::GridCell;
use alloc::collections::BTreeSet;
use core::cmp::Reverse;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_grid::Column;
use keybind_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(super) struct CellGap<'graph> {
    graph: &'graph ConflictGraph,
    assignment: &'graph Assignment,
    cell: GridCell,
}

impl Layer for CellGap<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for CellGap<'_> {}

impl CellGap<'_> {
    pub(super) fn maybe_pull_index(&self) -> Option<usize> {
        let gap_carriers = self.select_gap_carriers();
        if gap_carriers.is_empty() {
            return None;
        }
        let residents = self.assignment.select_residents(self.graph, self.cell);
        let cell_role = self.cell.grid_role();
        let nodes = self.graph.nodes().iter().enumerate();
        let role_nodes = nodes.filter(|(_, node)| node.grid_role() == cell_role);
        let candidates = role_nodes.filter(|(node_index, node)| {
            let neighbors = self.graph.neighbor_indexes(*node_index);
            self.is_right_neighbor(*node_index)
                && !node.slot_identity().has_pinned_position()
                && node
                    .carriers()
                    .identities()
                    .iter()
                    .any(|carrier| gap_carriers.contains(carrier))
                && !residents
                    .iter()
                    .any(|resident| neighbors.binary_search(resident).is_ok())
        });
        let best_candidate = candidates.min_by_key(|(node_index, node)| {
            let column = self.assignment.coordinate(*node_index).column();
            (column, Reverse(node.carriers().count()))
        });
        best_candidate.map(|(node_index, _)| node_index)
    }

    fn select_gap_carriers(&self) -> BTreeSet<ObjectIdentity> {
        let carrier_cards = self.graph.carrier_cards().iter();
        let gap_cards = carrier_cards.filter(|carrier_card| self.is_gap(carrier_card));
        BTreeSet::from_iter(gap_cards.map(|gap_card| gap_card.card_identity().carrier()))
    }

    fn is_gap(&self, carrier_card: &CarrierCard) -> bool {
        let coordinate = self.cell.coordinate();
        let node_indexes = carrier_card.node_indexes();
        carrier_card.card_identity().grid_role() == self.cell.grid_role()
            && !node_indexes.iter().any(|node_index| {
                self.assignment.maybe_resolved_coordinate(*node_index) == Some(coordinate)
            })
            && node_indexes.iter().any(|node_index| {
                self.is_right_neighbor(*node_index)
                    && self.source_column(*node_index) <= coordinate.column()
            })
    }

    fn is_right_neighbor(&self, node_index: usize) -> bool {
        let cell_coordinate = self.cell.coordinate();
        self.assignment
            .maybe_resolved_coordinate(node_index)
            .is_some_and(|coordinate| {
                coordinate.row() == cell_coordinate.row()
                    && coordinate.column() > cell_coordinate.column()
            })
    }

    fn source_column(&self, node_index: usize) -> Column {
        let node: &ConflictNode = self.graph.node(node_index);
        node.coordinate().column()
    }
}

impl<'graph> From<(&'graph ConflictGraph, &'graph Assignment, GridCell)> for CellGap<'graph> {
    fn from(
        (graph, assignment, cell): (&'graph ConflictGraph, &'graph Assignment, GridCell),
    ) -> Self {
        Self {
            graph,
            assignment,
            cell,
        }
    }
}
