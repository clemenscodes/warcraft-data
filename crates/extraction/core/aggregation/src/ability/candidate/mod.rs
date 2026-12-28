pub(crate) mod origin;

mod rank;

use crate::ability::text_search::AbilityTextSearch;
use crate::ability::worker::WorkerAbility;
use crate::icon_path::IconPath;
use crate::object::ObjectDraft;
use crate::source::ObjectSource;
use alloc::string::String;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::objects::object::definition::DefinitionRecord;
use extraction_core_record::objects::object::definition::ability::AbilityRecord;
use extraction_core_record::objects::object::definition::ability::OffState;
use extraction_core_record::race::Race;
use extraction_core_rule::ability::button::AbilityButton;
use origin::AbilityOrigin;
use rank::AbilityRank;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct AbilityCandidate<'source> {
    pub(crate) source: ObjectSource<'source>,
    pub(crate) race: Option<Race>,
    pub(crate) origin: AbilityOrigin<'source>,
}

impl Layer for AbilityCandidate<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for AbilityCandidate<'_> {}

impl<'source> AbilityCandidate<'source> {
    pub(crate) fn maybe_draft(&self) -> Option<ObjectDraft<'source>> {
        let name = self.maybe_name()?;
        let ability = AbilityRecord::from(self);
        Some(ObjectDraft {
            source: self.source,
            names: Vec::from([String::from(name)]),
            icons: self.resolve_icons(),
            race: None,
            definition: DefinitionRecord::from(ability),
        })
    }

    fn text_search(&self) -> AbilityTextSearch<'source> {
        let ObjectSource {
            game_data,
            identity_text,
        } = self.source;
        AbilityTextSearch {
            game_data,
            race: self.race,
            identity_text,
        }
    }

    fn maybe_name(&self) -> Option<&'source str> {
        let worker_name = match self.origin {
            AbilityOrigin::Engine => WorkerAbility::maybe_name(self.source.identity_text),
            AbilityOrigin::HeroRow { .. } | AbilityOrigin::HeroList | AbilityOrigin::UnitList => {
                None
            }
        };
        self.text_search().maybe_name().or(worker_name)
    }

    fn resolve_icons(&self) -> Vec<String> {
        let ability_icons = self.source.game_data.ability_icons.icons();
        let path_text = ability_icons.maybe_path(self.source.identity_text);
        let icon_path = IconPath::from(path_text.unwrap_or_default());
        match self.origin {
            AbilityOrigin::HeroRow { .. } => Vec::from([String::from(icon_path)]),
            AbilityOrigin::HeroList | AbilityOrigin::UnitList | AbilityOrigin::Engine => {
                icon_path.maybe_text().into_iter().collect()
            }
        }
    }

    fn resolve_button(&self) -> AbilityButton {
        let ObjectSource {
            game_data,
            identity_text,
        } = self.source;
        let ability_button = game_data.ability_buttons.maybe_similar_entry(identity_text);
        let button = ability_button.cloned().unwrap_or_default();
        let text_search = self.text_search();
        let ubertip = text_search.maybe_ubertip().map(String::from);
        let off_icons = game_data.ability_icons.off_icons();
        let off_icon = off_icons.maybe_path(identity_text).map(String::from);
        let (research_position, research_ubertip) = match self.origin {
            AbilityOrigin::Engine => (button.research_position.or(button.position), None),
            AbilityOrigin::HeroRow { .. } | AbilityOrigin::HeroList | AbilityOrigin::UnitList => (
                button.research_position,
                text_search.maybe_research_ubertip(),
            ),
        };
        AbilityButton {
            research_position,
            ubertip: ubertip.or(button.ubertip),
            research_ubertip: research_ubertip
                .map(String::from)
                .or(button.research_ubertip),
            off_icon: button.off_icon.or(off_icon),
            ..button
        }
    }

    fn maybe_resolved_text(&self, text: Option<String>) -> Option<String> {
        text.map(|text| self.source.resolve_text(&text))
    }
}

impl From<&AbilityCandidate<'_>> for AbilityRecord {
    fn from(candidate: &AbilityCandidate<'_>) -> Self {
        let source = candidate.source;
        let ability_mechanics = &source.game_data.ability_mechanics;
        let mechanic = ability_mechanics.maybe_entry(source.identity_text);
        let mechanic = mechanic.cloned().unwrap_or_default();
        let button = candidate.resolve_button();
        let rank = AbilityRank::from((candidate.origin, source.cells()));
        let off_icon = button.off_icon.as_deref().map(IconPath::from);
        let off_state = OffState {
            button_position: button.off_position,
            tip: candidate.maybe_resolved_text(button.off_tip),
            ubertip: candidate.maybe_resolved_text(button.off_ubertip),
            icon: off_icon.map(String::from),
        };
        Self {
            maximum_level: rank.maximum_level,
            class: rank.class,
            cooldowns: rank.cooldowns,
            evasion_chances: mechanic.evasion_chances,
            default_button_position: button.position,
            default_research_button_position: button.research_position,
            ubertip: candidate.maybe_resolved_text(button.ubertip),
            research_ubertip: candidate.maybe_resolved_text(button.research_ubertip),
            code: mechanic.code,
            morph_unit: mechanic.morph_unit,
            off_state,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::tests::fixture::game_data_factory;
    use extraction_core_rule::game_data::GameData;

    mod fixture {
        use super::*;

        pub(super) fn button_game_data_factory() -> GameData {
            let button_text = "[Adef]\nButtonpos=1,2\nUbertip=Button.\n\
                                 Researchubertip=\"Costs <Adef,Cost1>.\"\nUntip=Stop\n\
                                 Unubertip=\"Ends <Adef,Cost1>.\"\n\
                                 [Aslo]\nButtonpos=1,1\nResearchbuttonpos=0,0\nUnart=Own.blp\n";
            let ability_text = "[Adef]\nName=Defend\nUbertip=\"Uses <Adef,Cost1>.\"\n\
                                [Aslo]\nName=Slow\nResearchubertip=Text.\n";
            game_data_factory(&[
                ("humanabilityfunc.txt", button_text),
                ("humanabilitystrings.txt", ability_text),
                ("abilityskin.txt", "[Adef]\nArt=On.blp\nUnart=Off.blp\n"),
                (
                    "abilitydata.slk",
                    "alias|code|Cost1|UnitID1\nAdef|Adfn|7|hfoo",
                ),
            ])
        }

        pub(super) fn candidate_factory<'source>(
            game_data: &'source GameData,
            identity_text: &'source str,
            origin: AbilityOrigin<'source>,
        ) -> AbilityCandidate<'source> {
            AbilityCandidate {
                source: ObjectSource {
                    game_data,
                    identity_text,
                },
                race: Some(Race::Human),
                origin,
            }
        }
    }

    #[test]
    fn the_text_of_an_ability_precedes_the_text_of_its_button() {
        let game_data = fixture::button_game_data_factory();
        let candidates = ["Adef", "Aslo"].map(|identity_text| {
            fixture::candidate_factory(&game_data, identity_text, AbilityOrigin::UnitList)
        });

        let abilities = candidates.each_ref().map(AbilityRecord::from);

        let texts = abilities.each_ref().map(|ability| {
            (
                ability.ubertip.as_deref(),
                ability.research_ubertip.as_deref(),
            )
        });
        let off_icons = abilities
            .each_ref()
            .map(|ability| ability.off_state.icon.as_deref());
        let [ability, _] = &abilities;
        assert_eq!(
            texts,
            [
                (Some("Uses 7."), Some("\"Costs 7.\"")),
                (None, Some("Text."))
            ]
        );
        assert_eq!(off_icons, [Some("off.blp"), Some("own.blp")]);
        assert_eq!(ability.off_state.tip.as_deref(), Some("Stop"));
        assert_eq!(ability.off_state.ubertip.as_deref(), Some("\"Ends 7.\""));
        assert_eq!(ability.code.as_ref().map(|code| code.text()), Some("Adfn"));
        assert_eq!(
            ability.morph_unit.as_ref().map(|unit| unit.text()),
            Some("hfoo")
        );
    }

    #[test]
    fn an_ability_of_the_engine_has_its_position_in_the_research_panel() {
        let game_data = fixture::button_game_data_factory();
        let candidates = ["Adef", "Aslo"].map(|identity_text| {
            fixture::candidate_factory(&game_data, identity_text, AbilityOrigin::Engine)
        });

        let [ability, counterpart_ability] = candidates.each_ref().map(AbilityRecord::from);

        assert!(ability.default_button_position.is_some());
        assert_eq!(
            ability.default_research_button_position,
            ability.default_button_position
        );
        assert_ne!(
            counterpart_ability.default_research_button_position,
            counterpart_ability.default_button_position
        );
        assert_eq!(counterpart_ability.research_ubertip, None);
    }

    #[test]
    fn an_ability_without_a_name_is_no_object() {
        let game_data = GameData::default();
        let origins = [AbilityOrigin::UnitList, AbilityOrigin::Engine];

        let names = origins.map(|origin| {
            let candidate = fixture::candidate_factory(&game_data, "AHbu", origin);
            candidate.maybe_draft().map(|draft| draft.names)
        });

        let expectation = Vec::from([String::from("Build Structure")]);
        assert_eq!(names, [None, Some(expectation)]);
    }
}
