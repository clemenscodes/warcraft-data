use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_race::Race;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RaceRecord {
    Human,
    NightElf,
    Orc,
    Undead,
    Neutral,
}

impl Layer for RaceRecord {
    type Layer = InfrastructureLayer;
}

impl From<Race> for RaceRecord {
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

impl From<RaceRecord> for Race {
    fn from(record: RaceRecord) -> Self {
        match record {
            RaceRecord::Human => Self::Human,
            RaceRecord::NightElf => Self::NightElf,
            RaceRecord::Orc => Self::Orc,
            RaceRecord::Undead => Self::Undead,
            RaceRecord::Neutral => Self::Neutral,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_race_converts_into_its_record_and_back() {
        let races = Race::RACES;

        let records = races.map(RaceRecord::from);

        let text = serde_json::to_string(&records).unwrap();
        let expectation = r#"["human","orc","night_elf","undead","neutral"]"#;
        assert_eq!(text, expectation);
        assert_eq!(records.map(Race::from), races);
    }
}
