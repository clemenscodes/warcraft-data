use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use serde::{Deserialize, Serialize};
use warcraft_core_memory_value::byte::Byte;

#[repr(u8)]
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
pub enum GameResult {
    Victory = 0,
    Defeat = 1,
    Tie = 2,
    #[serde(rename = "Neutral")]
    NeutralResult = 3,
}

impl Layer for GameResult {
    type Layer = DomainLayer;
}

impl ValueObject for GameResult {}

impl From<Byte> for GameResult {
    fn from(byte: Byte) -> Self {
        match byte.byte() {
            0 => Self::Victory,
            1 => Self::Defeat,
            2 => Self::Tie,
            _ => Self::NeutralResult,
        }
    }
}

impl From<GameResult> for Byte {
    fn from(game_result: GameResult) -> Self {
        Self::from(game_result as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_byte_becomes_a_result_that_serializes_as_its_name() {
        let bytes = [0, 1, 2, 3, 4].map(Byte::from);

        let results = bytes.map(GameResult::from);

        let json = serde_json::to_string(&results).unwrap();
        let results_copy: [GameResult; 5] = serde_json::from_str(&json).unwrap();
        assert_eq!(json, r#"["Victory","Defeat","Tie","Neutral","Neutral"]"#);
        assert_eq!(results_copy, results);
    }

    #[test]
    fn a_result_is_the_byte_of_the_memory() {
        let game_results = [
            GameResult::Victory,
            GameResult::Defeat,
            GameResult::Tie,
            GameResult::NeutralResult,
        ];

        let bytes = game_results.map(Byte::from);

        let layout = [size_of::<GameResult>(), align_of::<GameResult>()];
        assert_eq!(bytes.map(u8::from), [0, 1, 2, 3]);
        assert_eq!(layout, [1, 1]);
    }
}
