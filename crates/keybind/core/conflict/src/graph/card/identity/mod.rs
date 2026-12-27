use domain_driven_design_core::identifier::Identifier;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use keybind_core_command_card::GridRole;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct CardIdentity {
    carrier: ObjectIdentity,
    grid_role: GridRole,
}

impl Layer for CardIdentity {
    type Layer = DomainLayer;
}

impl ValueObject for CardIdentity {}

impl Identifier for CardIdentity {}

impl CardIdentity {
    pub fn carrier(&self) -> ObjectIdentity {
        self.carrier
    }

    pub fn grid_role(&self) -> GridRole {
        self.grid_role
    }
}

impl From<(ObjectIdentity, GridRole)> for CardIdentity {
    fn from((carrier, grid_role): (ObjectIdentity, GridRole)) -> Self {
        Self { carrier, grid_role }
    }
}
