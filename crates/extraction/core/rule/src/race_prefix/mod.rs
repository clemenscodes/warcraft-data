mod error;

use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use error::RacePrefixError;
use extraction_core_record::race::Race;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct RacePrefix {
    race: Race,
}

impl Layer for RacePrefix {
    type Layer = DomainLayer;
}

impl ValueObject for RacePrefix {}

impl RacePrefix {
    pub fn race(&self) -> Race {
        self.race
    }
}

impl TryFrom<&str> for RacePrefix {
    type Error = RacePrefixError;

    fn try_from(identity_text: &str) -> Result<Self, Self::Error> {
        let race = match identity_text.as_bytes() {
            [b'h' | b'H', ..] => Ok(Race::Human),
            [b'e' | b'E', ..] => Ok(Race::NightElf),
            [b'o' | b'O', ..] => Ok(Race::Orc),
            [b'u' | b'U', ..] => Ok(Race::Undead),
            [b'n' | b'N', ..] => Ok(Race::Neutral),
            _ => Err(RacePrefixError::from(identity_text)),
        };
        race.map(|race| Self { race })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::format;
    use alloc::string::ToString;

    #[test]
    fn the_first_letter_of_an_identity_names_the_race() {
        let identity_texts = [
            "hpea", "egrm", "ogru", "uaco", "nvl0", "Hamg", "Edem", "Obla", "Udea", "Nngs",
        ];

        let races = identity_texts.map(|text| RacePrefix::try_from(text).unwrap().race());

        let expectation = [
            Race::Human,
            Race::NightElf,
            Race::Orc,
            Race::Undead,
            Race::Neutral,
        ];
        assert_eq!(races, [expectation, expectation].concat().as_slice());
    }

    #[test]
    fn an_identity_that_names_no_race_is_an_error() {
        let identity_texts = ["xyz", "Zeus", "1abc", ""];

        let errors = identity_texts.map(|text| RacePrefix::try_from(text).unwrap_err().to_string());

        let expectation = ["xyz", "Zeus", "1abc", ""]
            .map(|text| format!("the first letter of `{text}` names no race"));
        assert_eq!(errors, expectation);
    }
}
