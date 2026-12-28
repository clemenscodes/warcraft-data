use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_command_card::GridRole;
use keybind_core_grid::Coordinate;
use keybind_core_layout::GridLayout;

const SWEEP_ROLES: [GridRole; 4] = [
    GridRole::MainCommand,
    GridRole::BuildMenu,
    GridRole::UprootedForm,
    GridRole::HeroSkillTree,
];

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct GridCell {
    grid_role: GridRole,
    coordinate: Coordinate,
}

impl Layer for GridCell {
    type Layer = DomainLayer;
}

impl ValueObject for GridCell {}

impl GridCell {
    pub fn grid_role(&self) -> GridRole {
        self.grid_role
    }

    pub fn coordinate(&self) -> Coordinate {
        self.coordinate
    }

    pub(super) fn sweep_cells() -> impl Iterator<Item = Self> {
        GridLayout::coordinates()
            .flat_map(|coordinate| SWEEP_ROLES.map(|grid_role| Self::from((grid_role, coordinate))))
    }

    pub(super) fn maybe_next_coordinate(&self) -> Option<Coordinate> {
        GridLayout::coordinates()
            .skip_while(|coordinate| *coordinate != self.coordinate)
            .nth(1)
    }
}

impl From<(GridRole, Coordinate)> for GridCell {
    fn from((grid_role, coordinate): (GridRole, Coordinate)) -> Self {
        Self {
            grid_role,
            coordinate,
        }
    }
}
