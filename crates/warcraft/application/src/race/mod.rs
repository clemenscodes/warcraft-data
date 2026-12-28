mod error;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
pub use error::RaceError;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum Race {
    Human,
    NightElf,
    Orc,
    Undead,
    Neutral,
}

impl Layer for Race {
    type Layer = ApplicationLayer;
}

impl From<Race> for warcraft_core_race::Race {
    fn from(race: Race) -> Self {
        match race {
            Race::Human => Self::Human,
            Race::NightElf => Self::NightElf,
            Race::Orc => Self::Orc,
            Race::Undead => Self::Undead,
            Race::Neutral => Self::Neutral,
        }
    }
}

impl From<warcraft_core_race::Race> for Race {
    fn from(race: warcraft_core_race::Race) -> Self {
        match race {
            warcraft_core_race::Race::Human => Self::Human,
            warcraft_core_race::Race::NightElf => Self::NightElf,
            warcraft_core_race::Race::Orc => Self::Orc,
            warcraft_core_race::Race::Undead => Self::Undead,
            warcraft_core_race::Race::Neutral => Self::Neutral,
        }
    }
}

impl Race {
    pub const RACES: [Self; 5] = [
        Self::Human,
        Self::Orc,
        Self::NightElf,
        Self::Undead,
        Self::Neutral,
    ];

    pub fn slug(&self) -> &'static str {
        warcraft_core_race::Race::from(*self).slug()
    }
}

impl TryFrom<&str> for Race {
    type Error = RaceError;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        warcraft_core_race::Race::try_from(text)
            .map(Self::from)
            .map_err(RaceError::from)
    }
}

impl fmt::Display for Race {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let race = warcraft_core_race::Race::from(*self);
        fmt::Display::fmt(&race, formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_race_is_translated_into_its_counterpart_of_the_core() {
        let races = [
            Race::Human,
            Race::NightElf,
            Race::Orc,
            Race::Undead,
            Race::Neutral,
        ];

        let counterparts = races.map(warcraft_core_race::Race::from);

        let expectation = [
            warcraft_core_race::Race::Human,
            warcraft_core_race::Race::NightElf,
            warcraft_core_race::Race::Orc,
            warcraft_core_race::Race::Undead,
            warcraft_core_race::Race::Neutral,
        ];
        assert_eq!(counterparts, expectation);
        assert_eq!(counterparts.map(Race::from), races);
    }

    #[test]
    fn a_race_is_parsed_from_the_slug_and_the_label_it_reads_as() {
        let races = Race::RACES;

        let slugs = races.map(|race| race.slug());

        let labels = races.map(|race| race.to_string());
        assert_eq!(slugs, ["human", "orc", "nightelf", "undead", "neutral"]);
        assert_eq!(slugs.map(Race::try_from), races.map(Ok));
        assert_eq!(labels[2], "Night Elf");
        assert_eq!(Race::try_from(labels[2].as_str()), Ok(Race::NightElf));
    }

    #[test]
    fn a_text_that_names_no_race_is_an_error() {
        let text = "naga";

        let error = Race::try_from(text).unwrap_err();

        assert_eq!(error.to_string(), "`naga` names no race");
    }
}
