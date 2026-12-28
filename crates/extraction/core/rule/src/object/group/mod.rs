pub mod entries;

use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::race::Race;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum ObjectGroup {
    Race { race: Race },
    Item,
    Campaign,
    Commons,
}

impl Layer for ObjectGroup {
    type Layer = DomainLayer;
}

impl ValueObject for ObjectGroup {}

impl ObjectGroup {
    pub const GROUPS: [Self; 8] = [
        Self::Race { race: Race::Human },
        Self::Race {
            race: Race::NightElf,
        },
        Self::Race { race: Race::Orc },
        Self::Race { race: Race::Undead },
        Self::Race {
            race: Race::Neutral,
        },
        Self::Item,
        Self::Campaign,
        Self::Commons,
    ];

    pub fn has_upgrades(&self) -> bool {
        match self {
            Self::Race { race } => *race != Race::Neutral,
            Self::Item | Self::Campaign | Self::Commons => false,
        }
    }

    pub fn file_prefix(&self) -> &'static str {
        match self {
            Self::Race { race } => race.slug(),
            Self::Item => "item",
            Self::Campaign => "campaign",
            Self::Commons => "common",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_group_has_a_file_prefix_of_its_own() {
        let groups = ObjectGroup::GROUPS;

        let file_prefixes = groups.each_ref().map(ObjectGroup::file_prefix);

        let expectation = [
            "human", "nightelf", "orc", "undead", "neutral", "item", "campaign", "common",
        ];
        assert_eq!(file_prefixes, expectation);
    }
}
