use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::race::Race;
use extraction_core_rule::ability::text::AbilityText;
use extraction_core_rule::game_data::GameData;
use extraction_core_rule::object::group::ObjectGroup;

const NAME_GROUPS: [ObjectGroup; 7] = [
    ObjectGroup::Race { race: Race::Human },
    ObjectGroup::Race {
        race: Race::NightElf,
    },
    ObjectGroup::Race { race: Race::Orc },
    ObjectGroup::Race { race: Race::Undead },
    ObjectGroup::Race {
        race: Race::Neutral,
    },
    ObjectGroup::Item,
    ObjectGroup::Campaign,
];

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct AbilityTextSearch<'source> {
    pub(crate) game_data: &'source GameData,
    pub(crate) race: Option<Race>,
    pub(crate) identity_text: &'source str,
}

impl Layer for AbilityTextSearch<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for AbilityTextSearch<'_> {}

impl<'source> AbilityTextSearch<'source> {
    pub(crate) fn maybe_name(&self) -> Option<&'source str> {
        let ability_name = self.search_texts().next().map(|text| text.name.as_str());
        ability_name.or_else(|| self.maybe_unit_name())
    }

    pub(crate) fn maybe_ubertip(&self) -> Option<&'source str> {
        self.search_texts().find_map(|text| text.ubertip.as_deref())
    }

    pub(crate) fn maybe_research_ubertip(&self) -> Option<&'source str> {
        self.search_texts()
            .find_map(|text| text.research_ubertip.as_deref())
    }

    fn maybe_unit_name(&self) -> Option<&'source str> {
        let Self {
            game_data,
            identity_text,
            ..
        } = *self;
        NAME_GROUPS
            .into_iter()
            .flat_map(|group| game_data.unit_texts.maybe_entries(group))
            .find_map(|texts| texts.maybe_similar_entry(identity_text))
            .map(|text| text.name.as_str())
    }

    fn search_texts(&self) -> impl Iterator<Item = &'source AbilityText> {
        let Self {
            game_data,
            race,
            identity_text,
        } = *self;
        let race_group = race.map_or(ObjectGroup::Item, |race| ObjectGroup::Race { race });
        [race_group, ObjectGroup::Commons]
            .into_iter()
            .chain(NAME_GROUPS)
            .flat_map(|group| game_data.ability_texts.maybe_entries(group))
            .flat_map(|texts| texts.maybe_similar_entry(identity_text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::tests::fixture::game_data_factory;

    #[test]
    fn the_text_of_the_race_precedes_every_text_of_another_race() {
        let game_data = game_data_factory(&[
            (
                "humanabilitystrings.txt",
                "[Aslo]\nName=Slow\nUbertip=Slows.\n",
            ),
            (
                "orcabilitystrings.txt",
                "[Aslo]\nName=Lag\nResearchubertip=Lags.\n",
            ),
            ("itemabilitystrings.txt", "[Aslo]\nName=Potion\n"),
        ]);

        let text_searches = [Some(Race::Orc), Some(Race::Undead), None].map(|race| {
            AbilityTextSearch {
                game_data: &game_data,
                race,
                identity_text: "aslo",
            }
        });

        let names = text_searches.map(|text_search| text_search.maybe_name());
        let ubertips = text_searches.map(|text_search| text_search.maybe_ubertip());
        let research_ubertips = text_searches
            .map(|text_search| text_search.maybe_research_ubertip());
        assert_eq!(names, [Some("Lag"), Some("Slow"), Some("Potion")]);
        assert_eq!(ubertips, [Some("Slows."); 3]);
        assert_eq!(research_ubertips, [Some("Lags."); 3]);
    }

    #[test]
    fn an_ability_without_a_text_has_the_name_of_a_unit() {
        let game_data = game_data_factory(&[("humanunitstrings.txt", "[hfoo]\nName=Footman\n")]);

        let names = ["hfoo", "hkni"].map(|identity_text| {
            let text_search = AbilityTextSearch {
                game_data: &game_data,
                race: None,
                identity_text,
            };
            text_search.maybe_name()
        });

        assert_eq!(names, [Some("Footman"), None]);
    }
}
