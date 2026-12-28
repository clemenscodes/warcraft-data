use crate::command_card::GridRole;
use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct NodeIdentity {
    slot_identity: SlotIdentity,
    grid_role: GridRole,
}

impl Layer for NodeIdentity {
    type Layer = ApplicationLayer;
}

impl ReadModel for NodeIdentity {}

impl From<keybind_core_conflict::graph::node::NodeIdentity> for NodeIdentity {
    fn from(node_identity: keybind_core_conflict::graph::node::NodeIdentity) -> Self {
        Self {
            slot_identity: SlotIdentity::from(node_identity.slot_identity()),
            grid_role: GridRole::from(node_identity.grid_role()),
        }
    }
}

impl NodeIdentity {
    pub fn slot_identity(&self) -> SlotIdentity {
        self.slot_identity
    }

    pub fn grid_role(&self) -> GridRole {
        self.grid_role
    }
}
