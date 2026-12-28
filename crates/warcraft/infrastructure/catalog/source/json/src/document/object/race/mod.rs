use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::race::Race;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RaceDocument {
    Human,
    NightElf,
    Orc,
    Undead,
    Neutral,
}

impl Layer for RaceDocument {
    type Layer = InfrastructureLayer;
}

impl From<Race> for RaceDocument {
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

impl From<RaceDocument> for Race {
    fn from(document: RaceDocument) -> Self {
        match document {
            RaceDocument::Human => Self::Human,
            RaceDocument::NightElf => Self::NightElf,
            RaceDocument::Orc => Self::Orc,
            RaceDocument::Undead => Self::Undead,
            RaceDocument::Neutral => Self::Neutral,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_race_converts_into_its_record_and_back() {
        let races = Race::RACES;

        let documents = races.map(RaceDocument::from);

        let text = serde_json::to_string(&documents).unwrap();
        let expectation = r#"["human","orc","night_elf","undead","neutral"]"#;
        assert_eq!(text, expectation);
        assert_eq!(documents.map(Race::from), races);
    }
}
