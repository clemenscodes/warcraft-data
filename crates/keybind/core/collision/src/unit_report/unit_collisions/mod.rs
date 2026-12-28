use crate::unit_report::hotkey_collision::HotkeyCollision;
use crate::unit_report::position_collision::PositionCollision;
use alloc::format;
use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
use keybind_core_command_card::UnitGrids;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_identity::ObjectIdentity;
use keybind_core_layout::GridLayout;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitCollisions {
    unit_name: String,
    unit_identity: ObjectIdentity,
    position_collisions: Vec<PositionCollision>,
    hotkey_collisions: Vec<HotkeyCollision>,
}

impl Layer for UnitCollisions {
    type Layer = DomainLayer;
}

impl ReadModel for UnitCollisions {}

impl From<(&UnitGrids, &str, &CustomKeys, &GridLayout)> for UnitCollisions {
    fn from(
        (unit_grids, unit_name, custom_keys, grid_layout): (
            &UnitGrids,
            &str,
            &CustomKeys,
            &GridLayout,
        ),
    ) -> Self {
        let command_grids = unit_grids.command_grids().iter();
        let position_collisions = command_grids
            .clone()
            .flat_map(|command_grid| {
                PositionCollision::compose_collisions(command_grid, custom_keys)
            })
            .collect();
        let hotkey_collisions = command_grids
            .flat_map(|command_grid| {
                HotkeyCollision::compose_collisions(command_grid, custom_keys, grid_layout)
            })
            .collect();
        Self {
            unit_name: String::from(unit_name),
            unit_identity: unit_grids.unit_identity(),
            position_collisions,
            hotkey_collisions,
        }
    }
}

impl UnitCollisions {
    pub fn unit_name(&self) -> &str {
        &self.unit_name
    }

    pub fn unit_identity(&self) -> ObjectIdentity {
        self.unit_identity
    }

    pub fn position_collisions(&self) -> &[PositionCollision] {
        &self.position_collisions
    }

    pub fn hotkey_collisions(&self) -> &[HotkeyCollision] {
        &self.hotkey_collisions
    }

    pub(crate) fn has_collision(&self) -> bool {
        !self.position_collisions.is_empty() || !self.hotkey_collisions.is_empty()
    }
}

impl fmt::Display for UnitCollisions {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let position_lines = self.position_collisions.iter().map(ToString::to_string);
        let hotkey_lines = self.hotkey_collisions.iter().map(ToString::to_string);
        let line_text: String = position_lines
            .chain(hotkey_lines)
            .map(|line| format!("{line}\n"))
            .collect();
        let unit_text = self.unit_identity.text();
        write!(formatter, "{} ({unit_text}):\n{line_text}", self.unit_name)
    }
}
