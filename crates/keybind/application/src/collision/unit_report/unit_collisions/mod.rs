use crate::collision::unit_report::hotkey_collision::HotkeyCollision;
use crate::collision::unit_report::position_collision::PositionCollision;
use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitCollisions {
    unit_identity: ObjectIdentity,
    unit_name: String,
    position_collisions: Vec<PositionCollision>,
    hotkey_collisions: Vec<HotkeyCollision>,
}

impl Layer for UnitCollisions {
    type Layer = ApplicationLayer;
}

impl ReadModel for UnitCollisions {}

impl From<&keybind_core_collision::unit_report::UnitCollisions> for UnitCollisions {
    fn from(unit_collisions: &keybind_core_collision::unit_report::UnitCollisions) -> Self {
        Self {
            unit_identity: ObjectIdentity::from(unit_collisions.unit_identity()),
            unit_name: String::from(unit_collisions.unit_name()),
            position_collisions: unit_collisions
                .position_collisions()
                .iter()
                .map(PositionCollision::from)
                .collect(),
            hotkey_collisions: unit_collisions
                .hotkey_collisions()
                .iter()
                .map(HotkeyCollision::from)
                .collect(),
        }
    }
}

impl UnitCollisions {
    pub fn unit_identity(&self) -> ObjectIdentity {
        self.unit_identity
    }

    pub fn unit_name(&self) -> &str {
        &self.unit_name
    }

    pub fn position_collisions(&self) -> &[PositionCollision] {
        &self.position_collisions
    }

    pub fn hotkey_collisions(&self) -> &[HotkeyCollision] {
        &self.hotkey_collisions
    }
}
