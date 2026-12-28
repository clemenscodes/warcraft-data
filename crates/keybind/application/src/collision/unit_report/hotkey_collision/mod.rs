use crate::command_card::GridRole;
use crate::coordinate::Coordinate;
use crate::key::letter::Letter;
use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct HotkeyCollision {
    grid_role: GridRole,
    coordinate: Coordinate,
    letter: Letter,
    slot_identities: Vec<SlotIdentity>,
}

impl Layer for HotkeyCollision {
    type Layer = ApplicationLayer;
}

impl ReadModel for HotkeyCollision {}

impl From<&keybind_core_collision::unit_report::HotkeyCollision> for HotkeyCollision {
    fn from(hotkey_collision: &keybind_core_collision::unit_report::HotkeyCollision) -> Self {
        Self {
            grid_role: GridRole::from(hotkey_collision.grid_role()),
            coordinate: Coordinate::from(hotkey_collision.coordinate()),
            letter: Letter::from(hotkey_collision.letter()),
            slot_identities: hotkey_collision
                .slot_identities()
                .iter()
                .copied()
                .map(SlotIdentity::from)
                .collect(),
        }
    }
}

impl HotkeyCollision {
    pub fn grid_role(&self) -> GridRole {
        self.grid_role
    }

    pub fn coordinate(&self) -> Coordinate {
        self.coordinate
    }

    pub fn letter(&self) -> Letter {
        self.letter
    }

    pub fn slot_identities(&self) -> &[SlotIdentity] {
        &self.slot_identities
    }
}
