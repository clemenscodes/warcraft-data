use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_command_card::GridRole;
use keybind_core_grid::{Column, Coordinate, Row};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct CellContext {
    row: Row,
    column: Column,
    grid_role: GridRole,
}

impl Layer for CellContext {
    type Layer = DomainLayer;
}

impl ValueObject for CellContext {}

impl From<(Coordinate, GridRole)> for CellContext {
    fn from((coordinate, grid_role): (Coordinate, GridRole)) -> Self {
        Self {
            row: coordinate.row(),
            column: coordinate.column(),
            grid_role,
        }
    }
}

impl CellContext {
    pub(crate) fn coordinate(&self) -> Coordinate {
        Coordinate::from((self.column, self.row))
    }

    pub(crate) fn grid_role(&self) -> GridRole {
        self.grid_role
    }
}
