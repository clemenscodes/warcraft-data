use crate::graph::{Carriers, ConflictGraph};
use crate::queue::group::{AssignmentGroup, GroupCause};
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_grid::Coordinate;
use keybind_core_slot::SlotIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MoveReason {
    Fight {
        anchor: SlotIdentity,
        carriers: Carriers,
    },
    Spill {
        source: Coordinate,
    },
    Swap {
        counterpart: SlotIdentity,
    },
    GapPull {
        source: Coordinate,
    },
}

impl Layer for MoveReason {
    type Layer = DomainLayer;
}

impl ValueObject for MoveReason {}

impl From<(&ConflictGraph, &AssignmentGroup, usize)> for MoveReason {
    fn from((graph, group, node_index): (&ConflictGraph, &AssignmentGroup, usize)) -> Self {
        let anchor_index = group.anchor_index();
        let anchor_node = graph.node(anchor_index);
        let anchor = anchor_node.slot_identity();
        match group.cause() {
            GroupCause::Fight => Self::Fight {
                anchor,
                carriers: anchor_node.carriers().clone(),
            },
            GroupCause::GapPull { source } => Self::GapPull { source },
            GroupCause::Spill { .. } if node_index != anchor_index => Self::Swap {
                counterpart: anchor,
            },
            GroupCause::Spill { source } if group.cell().coordinate().row() != source.row() => {
                Self::Spill { source }
            }
            GroupCause::Spill { source } => match group.mover_indexes().first() {
                Some(incumbent_index) => Self::Swap {
                    counterpart: graph.node(*incumbent_index).slot_identity(),
                },
                None => Self::GapPull { source },
            },
        }
    }
}

impl fmt::Display for MoveReason {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fight { anchor, carriers } => {
                let carrier_count = carriers.count();
                write!(
                    formatter,
                    "lost fight to {anchor} ({carrier_count} carriers)"
                )
            }
            Self::Spill { source } => write!(formatter, "spilled from stuck cell ({source})"),
            Self::Swap { counterpart } => write!(formatter, "swapped with {counterpart}"),
            Self::GapPull { source } => write!(formatter, "gap-pulled from ({source})"),
        }
    }
}
