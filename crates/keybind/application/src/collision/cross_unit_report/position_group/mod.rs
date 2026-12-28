use crate::collision::cross_unit_report::affected_unit::AffectedUnit;
use crate::collision::cross_unit_report::shared_slot::SharedSlot;
use crate::command_card::GridRole;
use crate::coordinate::Coordinate;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PositionGroup {
    coordinate: Coordinate,
    grid_role: GridRole,
    shared_slots: Vec<SharedSlot>,
    affected_units: Vec<AffectedUnit>,
}

impl Layer for PositionGroup {
    type Layer = ApplicationLayer;
}

impl ReadModel for PositionGroup {}

impl From<&keybind_core_collision::cross_unit_report::PositionGroup> for PositionGroup {
    fn from(position_group: &keybind_core_collision::cross_unit_report::PositionGroup) -> Self {
        Self {
            coordinate: Coordinate::from(position_group.coordinate()),
            grid_role: GridRole::from(position_group.grid_role()),
            shared_slots: position_group
                .shared_slots()
                .iter()
                .map(SharedSlot::from)
                .collect(),
            affected_units: position_group
                .affected_units()
                .iter()
                .map(AffectedUnit::from)
                .collect(),
        }
    }
}

impl PositionGroup {
    pub fn coordinate(&self) -> Coordinate {
        self.coordinate
    }

    pub fn grid_role(&self) -> GridRole {
        self.grid_role
    }

    pub fn shared_slots(&self) -> &[SharedSlot] {
        &self.shared_slots
    }

    pub fn affected_units(&self) -> &[AffectedUnit] {
        &self.affected_units
    }
}
