use crate::catalog::Catalog;
use crate::command_card::CommandCard;
use crate::command_card::command_grid::CommandGrid;
use crate::command_card::role::GridRole;
use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitGrids {
    unit_identity: ObjectIdentity,
    command_grids: Vec<CommandGrid>,
}

impl Layer for UnitGrids {
    type Layer = ApplicationLayer;
}

impl ReadModel for UnitGrids {}

impl From<&keybind_core_command_card::UnitGrids> for UnitGrids {
    fn from(unit_grids: &keybind_core_command_card::UnitGrids) -> Self {
        let command_grids = unit_grids.command_grids().iter().copied();
        Self {
            unit_identity: ObjectIdentity::from(unit_grids.unit_identity()),
            command_grids: command_grids.map(CommandGrid::from).collect(),
        }
    }
}

impl From<ObjectIdentity> for UnitGrids {
    fn from(unit_identity: ObjectIdentity) -> Self {
        let core_identity = keybind_core_identity::ObjectIdentity::from(unit_identity);
        let unit_grids = keybind_core_command_card::UnitGrids::from(core_identity);
        Self::from(&unit_grids)
    }
}

impl From<(&Catalog, ObjectIdentity)> for UnitGrids {
    fn from((catalog, unit_identity): (&Catalog, ObjectIdentity)) -> Self {
        let core_identity = keybind_core_identity::ObjectIdentity::from(unit_identity);
        let core_catalog = catalog.content();
        let unit_grids = keybind_core_command_card::UnitGrids::from((core_catalog, core_identity));
        Self::from(&unit_grids)
    }
}

impl UnitGrids {
    pub fn unit_identity(&self) -> ObjectIdentity {
        self.unit_identity
    }

    pub fn command_grids(&self) -> &[CommandGrid] {
        &self.command_grids
    }

    pub fn maybe_command_card(&self, grid_role: GridRole) -> Option<&CommandCard> {
        let mut command_grids = self.command_grids.iter();
        let command_grid = command_grids.find(|command_grid| command_grid.grid_role() == grid_role);
        command_grid.map(CommandGrid::command_card)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_identity_without_a_unit_has_an_empty_main_grid() {
        let unit_identity = ObjectIdentity::new("none");

        let unit_grids = UnitGrids::from(unit_identity);

        let command_grid = &unit_grids.command_grids()[0];
        assert_eq!(unit_grids.unit_identity(), unit_identity);
        assert_eq!(command_grid.grid_role(), GridRole::MainCommand);
        assert_eq!(command_grid.slot_identities().count(), 0);
        assert_eq!(command_grid.command_card(), &CommandCard::default());
        assert_eq!(unit_grids.maybe_command_card(GridRole::BuildMenu), None);
    }
}
