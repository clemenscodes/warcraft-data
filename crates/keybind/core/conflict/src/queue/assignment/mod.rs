use crate::graph::ConflictGraph;
use crate::graph::node::ConflictNode;
use crate::queue::cell::GridCell;
use crate::queue::fight::CellFight;
use crate::queue::gap::CellGap;
use crate::queue::group::{AssignmentGroup, GroupCause};
use crate::queue::scope::QueueScope;
use crate::queue::spill::{NodeSpill, SpillTarget};
use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use core::cmp::Reverse;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_grid::Coordinate;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(super) struct Assignment {
    coordinates: Vec<Coordinate>,
    unresolved_indexes: BTreeSet<usize>,
    groups: Vec<AssignmentGroup>,
}

impl Layer for Assignment {
    type Layer = DomainLayer;
}

impl ValueObject for Assignment {}

impl Assignment {
    pub(super) fn groups(&self) -> &[AssignmentGroup] {
        &self.groups
    }

    pub(super) fn coordinate(&self, node_index: usize) -> Coordinate {
        self.coordinates[node_index]
    }

    pub(super) fn unresolved_indexes(&self) -> &BTreeSet<usize> {
        &self.unresolved_indexes
    }

    pub(super) fn has_unresolved_slot(&self, node_index: usize) -> bool {
        self.unresolved_indexes.contains(&node_index)
    }

    pub(super) fn maybe_resolved_coordinate(&self, node_index: usize) -> Option<Coordinate> {
        (!self.has_unresolved_slot(node_index)).then(|| self.coordinate(node_index))
    }

    pub(super) fn select_residents(&self, graph: &ConflictGraph, cell: GridCell) -> Vec<usize> {
        let nodes = graph.nodes().iter().enumerate();
        let residents = nodes.filter(|(node_index, node)| {
            node.grid_role() == cell.grid_role()
                && self.maybe_resolved_coordinate(*node_index) == Some(cell.coordinate())
        });
        Vec::from_iter(residents.map(|(node_index, _)| node_index))
    }

    fn sweep_cell(self, graph: &ConflictGraph, scope: QueueScope, cell: GridCell) -> Self {
        let residents = self.select_residents(graph, cell);
        let fight = CellFight::from((graph, scope, cell));
        let groups = fight.resolve_groups(&residents);
        let assignment = groups.into_iter().fold(self, Self::relocate_movers);
        let gap = CellGap::from((graph, &assignment, cell));
        match gap.maybe_pull_index() {
            Some(node_index) => assignment.pull_node(cell, node_index),
            None => assignment,
        }
    }

    fn relocate_movers(self, group: AssignmentGroup) -> Self {
        let Self {
            mut coordinates,
            mut unresolved_indexes,
            mut groups,
        } = self;
        match group.cell().maybe_next_coordinate() {
            Some(next_coordinate) => {
                for mover_index in group.mover_indexes() {
                    coordinates[*mover_index] = next_coordinate;
                }
            }
            None => unresolved_indexes.extend(group.mover_indexes()),
        }
        groups.push(group);
        Self {
            coordinates,
            unresolved_indexes,
            groups,
        }
    }

    fn pull_node(self, cell: GridCell, node_index: usize) -> Self {
        let source = self.coordinate(node_index);
        let cause = GroupCause::GapPull { source };
        let group = AssignmentGroup::from((cell, node_index, Vec::new(), cause));
        let Self {
            mut coordinates,
            unresolved_indexes,
            mut groups,
        } = self;
        coordinates[node_index] = cell.coordinate();
        groups.push(group);
        Self {
            coordinates,
            unresolved_indexes,
            groups,
        }
    }

    fn spill_node(self, graph: &ConflictGraph, node_index: usize) -> Self {
        let spill = NodeSpill::from((graph, &self, node_index));
        match spill.maybe_target() {
            Some(target) => {
                let grid_role = graph.node(node_index).grid_role();
                let cell = GridCell::from((grid_role, target.coordinate()));
                self.swap_node(cell, node_index, &target)
            }
            None => self,
        }
    }

    fn swap_node(self, cell: GridCell, node_index: usize, target: &SpillTarget) -> Self {
        let source = self.coordinate(node_index);
        let incumbent_indexes = target.incumbent_indexes();
        let cause = GroupCause::Spill { source };
        let group = AssignmentGroup::from((cell, node_index, incumbent_indexes.to_vec(), cause));
        let Self {
            mut coordinates,
            mut unresolved_indexes,
            mut groups,
        } = self;
        coordinates[node_index] = cell.coordinate();
        for incumbent_index in incumbent_indexes {
            coordinates[*incumbent_index] = source;
        }
        unresolved_indexes.remove(&node_index);
        groups.push(group);
        Self {
            coordinates,
            unresolved_indexes,
            groups,
        }
    }
}

impl From<(&ConflictGraph, QueueScope)> for Assignment {
    fn from((graph, scope): (&ConflictGraph, QueueScope)) -> Self {
        let coordinates = Vec::from_iter(graph.nodes().iter().map(ConflictNode::coordinate));
        let assignment = Self {
            coordinates,
            ..Self::default()
        };
        let assignment = GridCell::sweep_cells().fold(assignment, |assignment, cell| {
            assignment.sweep_cell(graph, scope, cell)
        });
        let mut spill_indexes = Vec::from_iter(assignment.unresolved_indexes.iter().copied());
        spill_indexes.sort_by_key(|node_index| Reverse(graph.node(*node_index).carriers().count()));
        spill_indexes
            .into_iter()
            .fold(assignment, |assignment, node_index| {
                assignment.spill_node(graph, node_index)
            })
    }
}
