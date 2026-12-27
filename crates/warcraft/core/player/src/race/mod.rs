pub mod preference;

use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use serde::{Deserialize, Serialize};
use warcraft_core_memory_value::byte::Byte;

#[repr(u8)]
#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Deserialize, Serialize,
)]
pub enum PlayerRace {
    #[default]
    #[serde(rename = "Unknown")]
    UnknownRace = 0,
    Human = 1,
    Orc = 2,
    Undead = 3,
    NightElf = 4,
    Demon = 5,
    #[serde(rename = "Last")]
    LastRace = 6,
    #[serde(rename = "Other")]
    ForeignRace = 7,
    Creep = 8,
    Commoner = 9,
    Critter = 10,
    Naga = 11,
}

impl Layer for PlayerRace {
    type Layer = DomainLayer;
}

impl ValueObject for PlayerRace {}

impl From<Byte> for PlayerRace {
    fn from(byte: Byte) -> Self {
        match byte.byte() {
            1 => Self::Human,
            2 => Self::Orc,
            3 => Self::Undead,
            4 => Self::NightElf,
            5 => Self::Demon,
            6 => Self::LastRace,
            7 => Self::ForeignRace,
            8 => Self::Creep,
            9 => Self::Commoner,
            10 => Self::Critter,
            11 => Self::Naga,
            _ => Self::UnknownRace,
        }
    }
}

impl From<PlayerRace> for Byte {
    fn from(player_race: PlayerRace) -> Self {
        Self::from(player_race as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_byte_becomes_a_race_that_serializes_as_its_name() {
        let bytes = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12].map(Byte::from);

        let player_races = bytes.map(PlayerRace::from);

        let json = serde_json::to_string(&player_races).unwrap();
        let expectation = concat!(
            r#"["Unknown","Human","Orc","Undead","NightElf","Demon","Last","#,
            r#""Other","Creep","Commoner","Critter","Naga","Unknown"]"#
        );
        let races_copy: [PlayerRace; 13] = serde_json::from_str(&json).unwrap();
        assert_eq!(json, expectation);
        assert_eq!(races_copy, player_races);
        assert_eq!(player_races[0], PlayerRace::default());
    }

    #[test]
    fn a_race_is_the_byte_of_the_memory() {
        let player_races = [
            PlayerRace::UnknownRace,
            PlayerRace::Human,
            PlayerRace::Orc,
            PlayerRace::Undead,
            PlayerRace::NightElf,
            PlayerRace::Demon,
            PlayerRace::LastRace,
            PlayerRace::ForeignRace,
            PlayerRace::Creep,
            PlayerRace::Commoner,
            PlayerRace::Critter,
            PlayerRace::Naga,
        ];

        let bytes = player_races.map(Byte::from);

        let layout = [size_of::<PlayerRace>(), align_of::<PlayerRace>()];
        assert_eq!(bytes.map(u8::from), [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
        assert_eq!(layout, [1, 1]);
    }
}
