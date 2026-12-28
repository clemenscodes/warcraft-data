mod identity;

use crate::command_card::GridRole;
use crate::conflict::graph::carriers::Carriers;
use crate::coordinate::Coordinate;
use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
pub use identity::NodeIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ConflictNode {
    node_identity: NodeIdentity,
    coordinate: Coordinate,
    carriers: Carriers,
}

impl Layer for ConflictNode {
    type Layer = ApplicationLayer;
}

impl ReadModel for ConflictNode {}

impl From<&keybind_core_conflict::graph::node::ConflictNode> for ConflictNode {
    fn from(conflict_node: &keybind_core_conflict::graph::node::ConflictNode) -> Self {
        Self {
            node_identity: NodeIdentity::from(conflict_node.node_identity()),
            coordinate: Coordinate::from(conflict_node.coordinate()),
            carriers: Carriers::from(conflict_node.carriers()),
        }
    }
}

impl ConflictNode {
    pub fn node_identity(&self) -> NodeIdentity {
        self.node_identity
    }

    pub fn slot_identity(&self) -> SlotIdentity {
        self.node_identity.slot_identity()
    }

    pub fn grid_role(&self) -> GridRole {
        self.node_identity.grid_role()
    }

    pub fn coordinate(&self) -> Coordinate {
        self.coordinate
    }

    pub fn carriers(&self) -> &Carriers {
        &self.carriers
    }
}
