use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use serde::{Deserialize, Serialize};
use warcraft_core_memory_value::byte::Byte;

#[repr(u8)]
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
pub enum ComputerDifficulty {
    #[serde(rename = "Newbie")]
    NewbieDifficulty = 0,
    #[serde(rename = "Normal")]
    NormalDifficulty = 1,
    #[serde(rename = "Insane")]
    InsaneDifficulty = 2,
}

impl Layer for ComputerDifficulty {
    type Layer = DomainLayer;
}

impl ValueObject for ComputerDifficulty {}

impl From<Byte> for ComputerDifficulty {
    fn from(byte: Byte) -> Self {
        match byte.byte() {
            1 => Self::NormalDifficulty,
            2 => Self::InsaneDifficulty,
            _ => Self::NewbieDifficulty,
        }
    }
}

impl From<ComputerDifficulty> for Byte {
    fn from(computer_difficulty: ComputerDifficulty) -> Self {
        Self::from(computer_difficulty as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_byte_becomes_a_difficulty_that_serializes_as_its_name() {
        let bytes = [0, 1, 2, 3].map(Byte::from);

        let difficulties = bytes.map(ComputerDifficulty::from);

        let json = serde_json::to_string(&difficulties).unwrap();
        let difficulties_copy: [ComputerDifficulty; 4] = serde_json::from_str(&json).unwrap();
        assert_eq!(json, r#"["Newbie","Normal","Insane","Newbie"]"#);
        assert_eq!(difficulties_copy, difficulties);
    }

    #[test]
    fn a_difficulty_is_the_byte_of_the_memory() {
        let computer_difficulties = [
            ComputerDifficulty::NewbieDifficulty,
            ComputerDifficulty::NormalDifficulty,
            ComputerDifficulty::InsaneDifficulty,
        ];

        let bytes = computer_difficulties.map(Byte::from);

        let layout = [
            size_of::<ComputerDifficulty>(),
            align_of::<ComputerDifficulty>(),
        ];
        assert_eq!(bytes.map(u8::from), [0, 1, 2]);
        assert_eq!(layout, [1, 1]);
    }
}
