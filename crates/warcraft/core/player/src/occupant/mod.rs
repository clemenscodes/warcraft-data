use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use serde::{Deserialize, Serialize};
use warcraft_core_memory_value::byte::Byte;

#[repr(u8)]
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
pub enum SlotOccupant {
    #[serde(rename = "Empty")]
    Vacancy = 0,
    Player = 1,
    Computer = 2,
    #[serde(rename = "Neutral")]
    NeutralPlayer = 3,
    Observer = 4,
    #[serde(rename = "None")]
    Absence = 5,
    #[serde(rename = "Other")]
    ForeignOccupant = 6,
}

impl Layer for SlotOccupant {
    type Layer = DomainLayer;
}

impl ValueObject for SlotOccupant {}

impl From<Byte> for SlotOccupant {
    fn from(byte: Byte) -> Self {
        match byte.byte() {
            1 => Self::Player,
            2 => Self::Computer,
            3 => Self::NeutralPlayer,
            4 => Self::Observer,
            5 => Self::Absence,
            6 => Self::ForeignOccupant,
            _ => Self::Vacancy,
        }
    }
}

impl From<SlotOccupant> for Byte {
    fn from(slot_occupant: SlotOccupant) -> Self {
        Self::from(slot_occupant as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_byte_becomes_an_occupant_that_serializes_as_its_name() {
        let bytes = [0, 1, 2, 3, 4, 5, 6, 7].map(Byte::from);

        let occupants = bytes.map(SlotOccupant::from);

        let json = serde_json::to_string(&occupants).unwrap();
        let expectation = concat!(
            r#"["Empty","Player","Computer","Neutral","#,
            r#""Observer","None","Other","Empty"]"#
        );
        let occupants_copy: [SlotOccupant; 8] = serde_json::from_str(&json).unwrap();
        assert_eq!(json, expectation);
        assert_eq!(occupants_copy, occupants);
    }

    #[test]
    fn an_occupant_is_the_byte_of_the_memory() {
        let slot_occupants = [
            SlotOccupant::Vacancy,
            SlotOccupant::Player,
            SlotOccupant::Computer,
            SlotOccupant::NeutralPlayer,
            SlotOccupant::Observer,
            SlotOccupant::Absence,
            SlotOccupant::ForeignOccupant,
        ];

        let bytes = slot_occupants.map(Byte::from);

        let layout = [size_of::<SlotOccupant>(), align_of::<SlotOccupant>()];
        assert_eq!(bytes.map(u8::from), [0, 1, 2, 3, 4, 5, 6]);
        assert_eq!(layout, [1, 1]);
    }
}
