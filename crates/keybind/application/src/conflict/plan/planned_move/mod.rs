use crate::conflict::graph::Carriers;
use crate::conflict::graph::node::NodeIdentity;
use crate::conflict::plan::reason::MoveReason;
use crate::coordinate::Coordinate;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlannedMove {
    node_identity: NodeIdentity,
    source: Coordinate,
    target: Coordinate,
    carriers: Carriers,
    reason: MoveReason,
}

impl Layer for PlannedMove {
    type Layer = ApplicationLayer;
}

impl ReadModel for PlannedMove {}

impl From<&keybind_core_conflict::plan::PlannedMove> for PlannedMove {
    fn from(planned_move: &keybind_core_conflict::plan::PlannedMove) -> Self {
        Self {
            node_identity: NodeIdentity::from(planned_move.node_identity()),
            source: Coordinate::from(planned_move.source()),
            target: Coordinate::from(planned_move.target()),
            carriers: Carriers::from(planned_move.carriers()),
            reason: MoveReason::from(planned_move.reason()),
        }
    }
}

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
}
