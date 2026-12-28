mod cause;

use crate::conflict::queue::cell::GridCell;
pub use cause::GroupCause;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AssignmentGroup {
    cell: GridCell,
    anchor_index: usize,
    mover_indexes: Vec<usize>,
    cause: GroupCause,
}

impl Layer for AssignmentGroup {
    type Layer = ApplicationLayer;
}

impl ReadModel for AssignmentGroup {}

impl From<&keybind_core_conflict::queue::group::AssignmentGroup> for AssignmentGroup {
    fn from(assignment_group: &keybind_core_conflict::queue::group::AssignmentGroup) -> Self {
        Self {
            cell: GridCell::from(assignment_group.cell()),
            anchor_index: assignment_group.anchor_index(),
            mover_indexes: assignment_group.mover_indexes().to_vec(),
            cause: GroupCause::from(assignment_group.cause()),
        }
    }
}

impl AssignmentGroup {
    pub fn cell(&self) -> GridCell {
        self.cell
    }

    pub fn anchor_index(&self) -> usize {
        self.anchor_index
    }

    pub fn mover_indexes(&self) -> &[usize] {
        &self.mover_indexes
    }

    pub fn cause(&self) -> GroupCause {
        self.cause
    }
}
