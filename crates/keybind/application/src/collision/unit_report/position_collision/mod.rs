use crate::command_card::GridRole;
use crate::coordinate::Coordinate;
use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PositionCollision {
    grid_role: GridRole,
    coordinate: Coordinate,
    slot_identities: Vec<SlotIdentity>,
}

impl Layer for PositionCollision {
    type Layer = ApplicationLayer;
}

impl ReadModel for PositionCollision {}

impl From<&keybind_core_collision::unit_report::PositionCollision> for PositionCollision {
    fn from(position_collision: &keybind_core_collision::unit_report::PositionCollision) -> Self {
        Self {
            grid_role: GridRole::from(position_collision.grid_role()),
            coordinate: Coordinate::from(position_collision.coordinate()),
            slot_identities: position_collision
                .slot_identities()
                .iter()
                .copied()
                .map(SlotIdentity::from)
                .collect(),
        }
    }
}

impl PositionCollision {
    pub fn grid_role(&self) -> GridRole {
        self.grid_role
    }

    pub fn coordinate(&self) -> Coordinate {
        self.coordinate
    }

    pub fn slot_identities(&self) -> &[SlotIdentity] {
        &self.slot_identities
    }
}
