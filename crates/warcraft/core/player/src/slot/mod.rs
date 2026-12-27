use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use serde::{Deserialize, Serialize};
use warcraft_core_memory_value::byte::Byte;

#[repr(u8)]
#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Deserialize, Serialize,
)]
pub enum SlotState {
    #[default]
    #[serde(rename = "Empty")]
    Vacancy = 0,
    #[serde(rename = "Playing")]
    Participation = 1,
    #[serde(rename = "Left")]
    Departure = 2,
}

impl Layer for SlotState {
    type Layer = DomainLayer;
}

impl ValueObject for SlotState {}

impl From<Byte> for SlotState {
    fn from(byte: Byte) -> Self {
        match byte.byte() {
            1 => Self::Participation,
            2 => Self::Departure,
            _ => Self::Vacancy,
        }
    }
}

impl From<SlotState> for Byte {
    fn from(slot_state: SlotState) -> Self {
        Self::from(slot_state as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slot_starts_as_a_vacancy() {
        let slot_state = SlotState::default();

        let vacancy = SlotState::from(Byte::default());

        assert_eq!(slot_state, SlotState::Vacancy);
        assert_eq!(slot_state, vacancy);
    }

    #[test]
    fn a_byte_becomes_a_state_that_serializes_as_its_name() {
        let bytes = [0, 1, 2, 3].map(Byte::from);

        let slot_states = bytes.map(SlotState::from);

        let json = serde_json::to_string(&slot_states).unwrap();
        let slot_states_copy: [SlotState; 4] = serde_json::from_str(&json).unwrap();
        assert_eq!(json, r#"["Empty","Playing","Left","Empty"]"#);
        assert_eq!(slot_states_copy, slot_states);
    }

    #[test]
    fn a_state_is_the_byte_of_the_memory() {
        let slot_states = [
            SlotState::Vacancy,
            SlotState::Participation,
            SlotState::Departure,
        ];

        let bytes = slot_states.map(Byte::from);

        let layout = [size_of::<SlotState>(), align_of::<SlotState>()];
        assert_eq!(bytes.map(u8::from), [0, 1, 2]);
        assert_eq!(layout, [1, 1]);
    }
}
