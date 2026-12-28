use crate::grid_role::GridRole;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_slot::{CommandCard, SlotIdentity};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct CommandGrid {
    grid_role: GridRole,
    command_card: CommandCard,
}

impl Layer for CommandGrid {
    type Layer = DomainLayer;
}

impl ValueObject for CommandGrid {}

impl From<(GridRole, CommandCard)> for CommandGrid {
    fn from((grid_role, command_card): (GridRole, CommandCard)) -> Self {
        Self {
            grid_role,
            command_card,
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

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;
    use keybind_core_grid::Coordinate;
    use keybind_core_identity::ObjectIdentity;

    #[test]
    fn a_grid_contains_the_slots_of_its_card() {
        let command_identity = ObjectIdentity::new("CmdStop");
        let slot_identity = SlotIdentity::Command { command_identity };
        let command_card = CommandCard::default()
            .try_insert_slot(Coordinate::default(), slot_identity)
            .unwrap();

        let command_grid = CommandGrid::from((GridRole::BuildMenu, command_card));

        assert_eq!(command_grid.grid_role(), GridRole::BuildMenu);
        assert_eq!(command_grid.command_card(), &command_card);
        assert_eq!(
            Vec::from_iter(command_grid.slot_identities()),
            [slot_identity]
        );
    }
}
