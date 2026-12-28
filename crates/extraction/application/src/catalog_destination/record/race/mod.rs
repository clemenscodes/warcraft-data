use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::race;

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

impl From<race::Race> for Race {
    fn from(race: race::Race) -> Self {
        match race {
            race::Race::Human => Self::Human,
            race::Race::NightElf => Self::NightElf,
            race::Race::Orc => Self::Orc,
            race::Race::Undead => Self::Undead,
            race::Race::Neutral => Self::Neutral,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_race_of_the_core_has_its_counterpart() {
        let races = [
            race::Race::Human,
            race::Race::NightElf,
            race::Race::Orc,
            race::Race::Undead,
            race::Race::Neutral,
        ];

        let counterparts = races.map(Race::from);

        assert_eq!(
            counterparts,
            [
                Race::Human,
                Race::NightElf,
                Race::Orc,
                Race::Undead,
                Race::Neutral,
            ]
        );
    }
}
