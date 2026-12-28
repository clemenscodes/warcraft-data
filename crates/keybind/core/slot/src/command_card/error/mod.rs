use crate::slot_identity::SlotIdentity;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_grid::Coordinate;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum CommandCardError {
    Occupant {
        coordinate: Coordinate,
        occupant: SlotIdentity,
    },
    FullCard {
        slot_identity: SlotIdentity,
    },
}

impl Layer for CommandCardError {
    type Layer = DomainLayer;
}

impl ValueObject for CommandCardError {}

impl From<(Coordinate, SlotIdentity)> for CommandCardError {
    fn from((coordinate, occupant): (Coordinate, SlotIdentity)) -> Self {
        Self::Occupant {
            coordinate,
            occupant,
        }
    }
}

impl From<SlotIdentity> for CommandCardError {
    fn from(slot_identity: SlotIdentity) -> Self {
        Self::FullCard { slot_identity }
    }
}

impl fmt::Display for CommandCardError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Occupant {
                coordinate,
                occupant,
            } => write!(
                formatter,
                "the cell {coordinate} of the command card already contains {occupant}"
            ),
            Self::FullCard { slot_identity } => write!(
                formatter,
                "the command card has no empty cell for {slot_identity}"
            ),
        }
    }
}

impl core::error::Error for CommandCardError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::slot_identity::tests::fixture::ability_factory;
    use alloc::string::ToString;

    #[test]
    fn the_error_names_the_slot_and_its_cell() {
        let ability = ability_factory("Ahrl");
        let errors = [
            CommandCardError::from((Coordinate::default(), ability)),
            CommandCardError::from(ability),
        ];

        let texts = errors.map(|error| error.to_string());

        let expectation = [
            "the cell 0,0 of the command card already contains Ahrl",
            "the command card has no empty cell for Ahrl",
        ];
        assert_eq!(texts, expectation);
    }
}
