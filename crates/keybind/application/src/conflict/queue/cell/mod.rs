use crate::command_card::GridRole;
use crate::coordinate::Coordinate;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct GridCell {
    grid_role: GridRole,
    coordinate: Coordinate,
}

impl Layer for GridCell {
    type Layer = ApplicationLayer;
}

impl ReadModel for GridCell {}

impl From<keybind_core_conflict::queue::GridCell> for GridCell {
    fn from(grid_cell: keybind_core_conflict::queue::GridCell) -> Self {
        Self {
            grid_role: GridRole::from(grid_cell.grid_role()),
            coordinate: Coordinate::from(grid_cell.coordinate()),
        }
    }
}

impl GridCell {
    pub fn grid_role(&self) -> GridRole {
        self.grid_role
    }

    pub fn coordinate(&self) -> Coordinate {
        self.coordinate
    }
}
