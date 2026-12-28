use domain_driven_design_application::identifier::Identifier;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_command_card::GridRole;
use keybind_core_slot::SlotIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct NodeIdentity {
    slot_identity: SlotIdentity,
    grid_role: GridRole,
}

impl Layer for NodeIdentity {
    type Layer = DomainLayer;
}

impl ValueObject for NodeIdentity {}

impl Identifier for NodeIdentity {}

impl NodeIdentity {
    pub fn slot_identity(&self) -> SlotIdentity {
        self.slot_identity
    }

    pub fn grid_role(&self) -> GridRole {
        self.grid_role
    }
}

impl From<(SlotIdentity, GridRole)> for NodeIdentity {
    fn from((slot_identity, grid_role): (SlotIdentity, GridRole)) -> Self {
        Self {
            slot_identity,
            grid_role,
        }
    }
}
