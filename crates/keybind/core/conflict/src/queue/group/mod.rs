mod cause;

use crate::queue::cell::GridCell;
use alloc::vec::Vec;
pub use cause::GroupCause;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AssignmentGroup {
    cell: GridCell,
    anchor_index: usize,
    mover_indexes: Vec<usize>,
    cause: GroupCause,
}

impl Layer for AssignmentGroup {
    type Layer = DomainLayer;
}

impl ValueObject for AssignmentGroup {}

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

    pub(crate) fn relocated_indexes(&self) -> impl Iterator<Item = usize> {
        let anchor_index = match self.cause {
            GroupCause::Fight => None,
            GroupCause::GapPull { .. } | GroupCause::Spill { .. } => Some(self.anchor_index),
        };
        anchor_index
            .into_iter()
            .chain(self.mover_indexes.iter().copied())
    }
}

impl From<(GridCell, usize, Vec<usize>, GroupCause)> for AssignmentGroup {
    fn from(
        (cell, anchor_index, mover_indexes, cause): (GridCell, usize, Vec<usize>, GroupCause),
    ) -> Self {
        Self {
            cell,
            anchor_index,
            mover_indexes,
            cause,
        }
    }
}
