use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum Race {
    Human,
    NightElf,
    Orc,
    Undead,
    Neutral,
}

impl Layer for Race {
    type Layer = DomainLayer;
}

impl ValueObject for Race {}

impl Race {
    pub const RACES: [Self; 5] = [
        Self::Human,
        Self::Orc,
        Self::NightElf,
        Self::Undead,
        Self::Neutral,
    ];

    pub fn slug(&self) -> &'static str {
        match self {
            Self::Human => "human",
            Self::Orc => "orc",
            Self::NightElf => "nightelf",
            Self::Undead => "undead",
            Self::Neutral => "neutral",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_races_are_in_the_order_of_the_game_and_have_the_slugs_of_its_files() {
        let slugs = Race::RACES.map(|race| race.slug());

        assert_eq!(slugs, ["human", "orc", "nightelf", "undead", "neutral"]);
    }
}
