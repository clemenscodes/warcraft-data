mod error;

use crate::slot_identity::SlotIdentity;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use error::CommandCardError;
use keybind_core_grid::Coordinate;

const COLUMN_COUNT: usize = 4;
const ROW_COUNT: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct CommandCard {
    rows: [[Option<SlotIdentity>; COLUMN_COUNT]; ROW_COUNT],
}

impl Layer for CommandCard {
    type Layer = DomainLayer;
}

impl ValueObject for CommandCard {}

impl CommandCard {
    pub fn maybe_slot(&self, coordinate: Coordinate) -> Option<SlotIdentity> {
        let row_index = usize::from(coordinate.row());
        let column_index = usize::from(coordinate.column());
        self.rows[row_index][column_index]
    }

    pub fn slot_identities(&self) -> impl Iterator<Item = SlotIdentity> {
        self.rows.into_iter().flatten().flatten()
    }

    pub fn try_insert_slot(
        self,
        coordinate: Coordinate,
        slot_identity: SlotIdentity,
    ) -> Result<Self, CommandCardError> {
        if let Some(occupant) = self.maybe_slot(coordinate) {
            let error = CommandCardError::from((coordinate, occupant));
            return Err(error);
        }
        let row_index = usize::from(coordinate.row());
        let column_index = usize::from(coordinate.column());
        let Self { mut rows } = self;
        rows[row_index][column_index] = Some(slot_identity);
        Ok(Self { rows })
    }

    pub fn try_append_slot(self, slot_identity: SlotIdentity) -> Result<Self, CommandCardError> {
        let Self { mut rows } = self;
        let mut cells = rows.iter_mut().flatten();
        match cells.find(|cell| cell.is_none()) {
            Some(cell) => {
                *cell = Some(slot_identity);
                Ok(Self { rows })
            }
            None => Err(CommandCardError::from(slot_identity)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::slot_identity::tests::fixture::{ability_factory, command_factory};
    use alloc::vec::Vec;
    use keybind_core_grid::{Column, Row};

    #[test]
    fn the_default_card_has_no_slot() {
        let command_card = CommandCard::default();

        assert_eq!(command_card.slot_identities().next(), None);
        assert_eq!(command_card.maybe_slot(Coordinate::default()), None);
    }

    #[test]
    fn a_slot_is_in_the_cell_of_its_coordinate() {
        let top_coordinate = Coordinate::from((Column::LeftEdge, Row::Top));
        let bottom_coordinate = Coordinate::from((Column::RightEdge, Row::Bottom));
        let ability = ability_factory("Ahrl");
        let command = command_factory("CmdAttack");

        let command_card = CommandCard::default()
            .try_insert_slot(bottom_coordinate, command)
            .and_then(|command_card| command_card.try_insert_slot(top_coordinate, ability))
            .unwrap();

        assert_eq!(command_card.maybe_slot(top_coordinate), Some(ability));
        assert_eq!(command_card.maybe_slot(bottom_coordinate), Some(command));
        assert_eq!(
            Vec::from_iter(command_card.slot_identities()),
            [ability, command]
        );
    }

    #[test]
    fn a_slot_for_an_occupied_cell_is_an_error() {
        let coordinate = Coordinate::from((Column::LeftCenter, Row::Middle));
        let ability = ability_factory("Ahrl");
        let command = command_factory("CmdAttack");
        let command_card = CommandCard::default()
            .try_insert_slot(coordinate, ability)
            .unwrap();

        let outcome = command_card.try_insert_slot(coordinate, command);

        assert_eq!(outcome, Err(CommandCardError::from((coordinate, ability))));
        assert_eq!(command_card.maybe_slot(coordinate), Some(ability));
    }

    #[test]
    fn a_slot_without_a_coordinate_is_in_the_first_empty_cell() {
        let ability = ability_factory("Ahrl");
        let command = command_factory("CmdMove");
        let command_card = CommandCard::default()
            .try_insert_slot(Coordinate::default(), ability)
            .unwrap();

        let command_card = command_card.try_append_slot(command).unwrap();

        let coordinate = Coordinate::from((Column::LeftCenter, Row::Top));
        assert_eq!(command_card.maybe_slot(coordinate), Some(command));
    }

    #[test]
    fn a_slot_for_a_full_card_is_an_error() {
        let ability = ability_factory("Ahrl");
        let rows = [[Some(ability); COLUMN_COUNT]; ROW_COUNT];
        let command_card = CommandCard { rows };
        let command = command_factory("CmdMove");

        let outcome = command_card.try_append_slot(command);

        assert_eq!(outcome, Err(CommandCardError::from(command)));
    }
}
