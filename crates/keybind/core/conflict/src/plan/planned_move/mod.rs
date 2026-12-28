use crate::graph::Carriers;
use crate::graph::node::{ConflictNode, NodeIdentity};
use crate::plan::reason::MoveReason;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_grid::Coordinate;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlannedMove {
    node_identity: NodeIdentity,
    source: Coordinate,
    target: Coordinate,
    carriers: Carriers,
    reason: MoveReason,
}

impl Layer for PlannedMove {
    type Layer = DomainLayer;
}

impl ValueObject for PlannedMove {}

impl PlannedMove {
    pub fn node_identity(&self) -> NodeIdentity {
        self.node_identity
    }

    pub fn source(&self) -> Coordinate {
        self.source
    }

    pub fn target(&self) -> Coordinate {
        self.target
    }

    pub fn carriers(&self) -> &Carriers {
        &self.carriers
    }

    pub fn reason(&self) -> &MoveReason {
        &self.reason
    }

    pub fn append_move(self, next_move: Self) -> Self {
        Self {
            target: next_move.target,
            reason: next_move.reason,
            ..self
        }
    }
}

impl From<(&ConflictNode, Coordinate, MoveReason)> for PlannedMove {
    fn from((node, target, reason): (&ConflictNode, Coordinate, MoveReason)) -> Self {
        Self {
            node_identity: node.node_identity(),
            source: node.coordinate(),
            target,
            carriers: node.carriers().clone(),
            reason,
        }
    }
}
