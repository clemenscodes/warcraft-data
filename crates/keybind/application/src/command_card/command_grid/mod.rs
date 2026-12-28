use crate::command_card::CommandCard;
use crate::command_card::role::GridRole;
use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct CommandGrid {
    grid_role: GridRole,
    command_card: CommandCard,
}

impl Layer for CommandGrid {
    type Layer = ApplicationLayer;
}

impl ReadModel for CommandGrid {}

impl From<keybind_core_command_card::CommandGrid> for CommandGrid {
    fn from(command_grid: keybind_core_command_card::CommandGrid) -> Self {
        Self {
            grid_role: GridRole::from(command_grid.grid_role()),
            command_card: CommandCard::from(*command_grid.command_card()),
        }
    }
}

impl CommandGrid {
    pub fn grid_role(&self) -> GridRole {
        self.grid_role
    }

    pub fn command_card(&self) -> &CommandCard {
        &self.command_card
    }

    pub fn slot_identities(&self) -> impl Iterator<Item = SlotIdentity> {
        self.command_card.slot_identities()
    }
}
