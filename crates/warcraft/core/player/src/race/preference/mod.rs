use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use serde::{Deserialize, Serialize};
use warcraft_core_memory_value::byte::Byte;

#[repr(u8)]
#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Deserialize, Serialize,
)]
pub enum RacePreference {
    Human = 0x01,
    Orc = 0x02,
    #[serde(rename = "Nightelf")]
    NightElf = 0x04,
    Undead = 0x08,
    Demon = 0x10,
    #[default]
    #[serde(rename = "Random")]
    RandomRace = 0x20,
    #[serde(rename = "UserSelectable")]
    SelectableRace = 0x40,
}

impl Layer for RacePreference {
    type Layer = DomainLayer;
}

impl ValueObject for RacePreference {}

impl From<Byte> for RacePreference {
    fn from(byte: Byte) -> Self {
        match byte.byte() {
            0x01 | 0x41 => Self::Human,
            0x02 | 0x42 => Self::Orc,
            0x04 | 0x44 => Self::NightElf,
            0x08 | 0x48 => Self::Undead,
            0x10 | 0x50 => Self::Demon,
            _ => Self::RandomRace,
        }
    }
}

impl From<RacePreference> for Byte {
    fn from(race_preference: RacePreference) -> Self {
        Self::from(race_preference as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_byte_becomes_the_same_preference_with_and_without_the_selectable_bit() {
        let bytes = [0x01, 0x02, 0x04, 0x08, 0x10, 0x20].map(Byte::from);
        let selectable_races = bytes.map(|byte| Byte::from(byte.byte() + 0x40));

        let race_preferences = bytes.map(RacePreference::from);

        let expectation = [
            RacePreference::Human,
            RacePreference::Orc,
            RacePreference::NightElf,
            RacePreference::Undead,
            RacePreference::Demon,
            RacePreference::RandomRace,
        ];
        assert_eq!(race_preferences, expectation);
        assert_eq!(selectable_races.map(RacePreference::from), expectation);
    }

    #[test]
    fn a_byte_of_no_race_is_a_random_race() {
        let bytes = [0x00, 0x03, 0x40].map(Byte::from);

        let race_preferences = bytes.map(RacePreference::from);

        assert_eq!(race_preferences, [RacePreference::default(); 3]);
        assert_eq!(race_preferences[0], RacePreference::RandomRace);
    }

    #[test]
    fn a_preference_serializes_as_its_name() {
        let race_preferences = [
            RacePreference::Human,
            RacePreference::Orc,
            RacePreference::NightElf,
            RacePreference::Undead,
            RacePreference::Demon,
            RacePreference::RandomRace,
            RacePreference::SelectableRace,
        ];

        let json = serde_json::to_string(&race_preferences).unwrap();

        let expectation = concat!(
            r#"["Human","Orc","Nightelf","Undead","#,
            r#""Demon","Random","UserSelectable"]"#
        );
        let preferences_copy: [RacePreference; 7] = serde_json::from_str(&json).unwrap();
        assert_eq!(json, expectation);
        assert_eq!(preferences_copy, race_preferences);
    }

    #[test]
    fn a_preference_is_the_byte_of_the_memory() {
        let race_preferences = [
            RacePreference::Human,
            RacePreference::Orc,
            RacePreference::NightElf,
            RacePreference::Undead,
            RacePreference::Demon,
            RacePreference::RandomRace,
            RacePreference::SelectableRace,
        ];

        let bytes = race_preferences.map(Byte::from);

        let layout = [size_of::<RacePreference>(), align_of::<RacePreference>()];
        assert_eq!(
            bytes.map(u8::from),
            [0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40]
        );
        assert_eq!(layout, [1, 1]);
    }
}
