mod transformation;

use crate::ability::slot::AbilitySlot;
use crate::ability::text_search::AbilityTextSearch;
use crate::ability::{PURCHASE_ABILITY, SELECTION_ABILITY};
use crate::racial_ability::RacialAbilities;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::identity::{IdentityList, RecordIdentity};
use extraction_core_record::objects::object::definition::unit::UnitKind;
use extraction_core_record::race::Race;
use extraction_core_rule::game_data::GameData;
use transformation::Transformation;

const PASSIVE_CODE: &str = "APai";
const UPGRADE_CODE: &str = "Acha";

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct ButtonAbilities<'source> {
    pub(crate) game_data: &'source GameData,
    pub(crate) race: Race,
    pub(crate) racial_abilities: &'source RacialAbilities<'source>,
    pub(crate) abilities: IdentityList,
}

impl Layer for ButtonAbilities<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for ButtonAbilities<'_> {}

impl<'source> ButtonAbilities<'source> {
    pub(crate) fn select_abilities(self, unit: &RecordIdentity) -> IdentityList {
        self.append_engine_abilities(unit)
            .omit_locked_abilities()
            .omit_source_abilities(unit)
            .omit_base_abilities()
            .omit_former_variants()
            .omit_former_occupants()
            .abilities
    }

    pub(crate) fn select_hero_abilities(self, kind: UnitKind) -> IdentityList {
        let racial_abilities: IdentityList = match kind {
            UnitKind::Hero => self.racial_abilities.select_abilities(self.race).collect(),
            UnitKind::Soldier | UnitKind::Worker | UnitKind::Structure => IdentityList::default(),
        };
        self.append_abilities(&racial_abilities)
            .omit_former_occupants()
            .abilities
    }

    fn append_abilities(self, supplement: &IdentityList) -> Self {
        let abilities = self.abilities.merge_list(supplement);
        Self { abilities, ..self }
    }

    fn append_engine_abilities(self, unit: &RecordIdentity) -> Self {
        let supplement = match unit.text() {
            "htow" => Some("Amic"),
            "nane" => Some("ACss"),
            _ => None,
        };
        let supplement = supplement.map(RecordIdentity::from).into_iter().collect();
        let abilities = self.append_abilities(&supplement);
        let purchase_ability = RecordIdentity::from(PURCHASE_ABILITY);
        let has_shop = (&abilities.abilities)
            .into_iter()
            .any(|ability| *ability == purchase_ability);
        let selection_ability = has_shop.then(|| RecordIdentity::from(SELECTION_ABILITY));
        let selection_abilities = selection_ability.into_iter().collect();
        abilities.append_abilities(&selection_abilities)
    }

    fn omit_locked_abilities(self) -> Self {
        let has_upgrade = (&self.abilities)
            .into_iter()
            .flat_map(|ability| self.maybe_code(ability))
            .any(|code| code.text() == UPGRADE_CODE);
        let ability_buttons = &self.game_data.ability_buttons;
        self.retain_abilities(|ability| {
            let button = ability_buttons.maybe_similar_entry(ability.text());
            !has_upgrade || button.is_none_or(|button| button.requirement.is_none())
        })
    }

    fn omit_source_abilities(self, unit: &RecordIdentity) -> Self {
        let game_data = self.game_data;
        let transformation = Transformation::maybe_transformation(game_data, unit);
        match transformation {
            Some(transformation) => {
                let Transformation {
                    ability,
                    source_unit,
                } = transformation;
                let source_abilities: Vec<&RecordIdentity> = game_data
                    .unit_skills
                    .maybe_entry(source_unit.text())
                    .into_iter()
                    .flat_map(|skills| &skills.abilities)
                    .filter(|counterpart| **counterpart != ability)
                    .collect();
                self.retain_abilities(|ability| !source_abilities.contains(&ability))
            }
            None => self,
        }
    }

    fn omit_base_abilities(self) -> Self {
        let base_abilities: Vec<RecordIdentity> = (&self.abilities)
            .into_iter()
            .filter_map(|ability| self.maybe_base_ability(ability).cloned())
            .collect();
        self.retain_abilities(|ability| !base_abilities.contains(ability))
    }

    fn omit_former_variants(self) -> Self {
        let passive_code = RecordIdentity::from(PASSIVE_CODE);
        let codes: Vec<Option<&RecordIdentity>> = (&self.abilities)
            .into_iter()
            .map(|ability| {
                self.maybe_code(ability)
                    .filter(|code| *code != ability && **code != passive_code)
            })
            .collect();
        self.retain_last_abilities(&codes)
    }

    fn omit_former_occupants(self) -> Self {
        let slots: Vec<Option<AbilitySlot<'_>>> = (&self.abilities)
            .into_iter()
            .map(|ability| self.maybe_slot(ability))
            .collect();
        self.retain_last_abilities(&slots)
    }

    fn maybe_code(&self, ability: &RecordIdentity) -> Option<&'source RecordIdentity> {
        let ability_mechanics = &self.game_data.ability_mechanics;
        ability_mechanics
            .maybe_entry(ability.text())
            .and_then(|mechanic| mechanic.code.as_ref())
    }

    fn maybe_base_ability(&self, ability: &RecordIdentity) -> Option<&'source RecordIdentity> {
        let maybe_position = |ability: &RecordIdentity| {
            let button = self.game_data.ability_buttons.maybe_entry(ability.text());
            button.and_then(|button| button.position)
        };
        let position = maybe_position(ability);
        self.maybe_code(ability).filter(|code| {
            *code != ability && position.is_some() && maybe_position(code) == position
        })
    }

    fn maybe_slot<'ability>(
        &self,
        ability: &'ability RecordIdentity,
    ) -> Option<AbilitySlot<'ability>>
    where
        'source: 'ability,
    {
        let identity_text = ability.text();
        let ability_buttons = &self.game_data.ability_buttons;
        let button = ability_buttons.maybe_similar_entry(identity_text);
        let position = button.and_then(|button| button.position);
        let text_search = AbilityTextSearch {
            game_data: self.game_data,
            race: Some(self.race),
            identity_text,
        };
        AbilitySlot::maybe_slot(position, text_search)
    }

    fn retain_abilities(self, accepts_ability: impl Fn(&RecordIdentity) -> bool) -> Self {
        let abilities = self
            .abilities
            .clone()
            .into_iter()
            .filter(accepts_ability)
            .collect();
        Self { abilities, ..self }
    }

    fn retain_last_abilities<Key: PartialEq>(&self, keys: &[Option<Key>]) -> Self {
        let abilities = (&self.abilities)
            .into_iter()
            .enumerate()
            .filter(|(index, _)| {
                let key = &keys[*index];
                key.is_none() || !keys[index + 1..].contains(key)
            })
            .map(|(_, ability)| ability.clone())
            .collect();
        Self {
            abilities,
            ..self.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::tests::fixture::{game_data_factory, identity_list_factory};

    mod fixture {
        use super::*;

        pub(super) const SLOT_TEXT: &str = "[Aold]\nButtonpos=2,2\n[Anew]\nButtonpos=2,2\n";

        pub(super) fn button_abilities_factory<'source>(
            game_data: &'source GameData,
            racial_abilities: &'source RacialAbilities<'source>,
            ability_texts: &[&str],
        ) -> ButtonAbilities<'source> {
            ButtonAbilities {
                game_data,
                race: Race::Human,
                racial_abilities,
                abilities: identity_list_factory(ability_texts),
            }
        }

        pub(super) fn abilities_factory(
            files: &[(&str, &str)],
            unit_text: &str,
            ability_texts: &[&str],
        ) -> IdentityList {
            let game_data = game_data_factory(files);
            let racial_abilities = RacialAbilities::from(&game_data);
            let abilities = button_abilities_factory(&game_data, &racial_abilities, ability_texts);
            abilities.select_abilities(&RecordIdentity::from(unit_text))
        }
    }

    #[test]
    fn the_engine_adds_abilities_no_file_lists() {
        let unit_texts = ["htow", "nane", "hvlt"];

        let ability_lists = unit_texts
            .map(|unit_text| fixture::abilities_factory(&[], unit_text, &["Apit"]));

        let expectation = [
            identity_list_factory(&["Apit", "Amic", "Anei"]),
            identity_list_factory(&["Apit", "ACss", "Anei"]),
            identity_list_factory(&["Apit", "Anei"]),
        ];
        assert_eq!(ability_lists, expectation);
    }

    #[test]
    fn a_unit_that_becomes_another_unit_has_no_ability_with_a_requirement() {
        let files = [
            ("abilitydata.slk", "alias|code\nAeco|Acha\nAdef|Adef"),
            (
                "humanabilityfunc.txt",
                "[Adef]\nRequires=Rhde\n[Aslo]\nButtonpos=0,2\n",
            ),
        ];
        let ability_texts = [["Adef", "Aslo", "Aeco"], ["Adef", "Aslo", "Ainv"]];

        let ability_lists = ability_texts
            .map(|texts| fixture::abilities_factory(&files, "hpea", &texts));

        let expectation = [
            identity_list_factory(&["Aslo", "Aeco"]),
            identity_list_factory(&["Adef", "Aslo", "Ainv"]),
        ];
        assert_eq!(ability_lists, expectation);
    }

    #[test]
    fn a_transformation_drops_the_abilities_of_its_source() {
        let ability_table = "alias|code|DataA1|DataB1\nAmil|Amil|hpea|hmil";
        let skill_table = "unitAbilID|abilList\nhpea|Amil,Ahar,Ahrp\nhmil|Amil,Ahar,Adef";
        let files = [
            ("abilitydata.slk", ability_table),
            ("unitabilities.slk", skill_table),
        ];

        let abilities = fixture::abilities_factory(&files, "hmil", &["Amil", "Ahar", "Adef"]);

        assert_eq!(abilities, identity_list_factory(&["Amil", "Adef"]));
    }

    #[test]
    fn a_unit_that_is_summoned_retains_the_abilities_of_its_summoner() {
        let files = [
            ("abilitydata.slk", "alias|code|UnitID1\nAHwe|AHwe|hwat"),
            (
                "unitabilities.slk",
                "unitAbilID|abilList\nHamg|AHwe,Ahar\nhwat|Ahar",
            ),
        ];

        let abilities = fixture::abilities_factory(&files, "hwat", &["Ahar"]);

        assert_eq!(abilities, identity_list_factory(&["Ahar"]));
    }

    #[test]
    fn an_ability_replaces_its_base_at_the_same_position() {
        let files = [
            (
                "abilitydata.slk",
                "alias|code\nAold|Aold\nAnew|Aold\nAslo|Adef",
            ),
            (
                "humanabilityfunc.txt",
                "[Aold]\nButtonpos=2,2\n[Anew]\nButtonpos=2,2\n\
                 [Adef]\nButtonpos=0,2\n[Aslo]\nButtonpos=1,2\n",
            ),
        ];

        let abilities = fixture::abilities_factory(
            &files,
            "hfoo",
            &["Anew", "Aold", "Aslo", "Adef"],
        );

        assert_eq!(abilities, identity_list_factory(&["Anew", "Aslo", "Adef"]));
    }

    #[test]
    fn the_last_ability_with_the_same_code_remains() {
        let files = [(
            "abilitydata.slk",
            "alias|code\nAold|Abas\nAnew|Abas\nAaaa|APai\nAbbb|APai",
        )];

        let abilities = fixture::abilities_factory(
            &files,
            "hfoo",
            &["Aold", "Anew", "Aaaa", "Abbb"],
        );

        assert_eq!(abilities, identity_list_factory(&["Anew", "Aaaa", "Abbb"]));
    }

    #[test]
    fn the_last_ability_in_a_slot_remains() {
        let name_texts = [
            "[Aold]\nName=Mount\n[Anew]\nName=Mount\n",
            "[Aold]\nName=Devour\n[Anew]\nName=Absorb\n",
        ];

        let ability_lists = name_texts.map(|name_text| {
            let files = [
                ("humanabilityfunc.txt", fixture::SLOT_TEXT),
                ("humanabilitystrings.txt", name_text),
            ];
            fixture::abilities_factory(&files, "hfoo", &["Aold", "Anew"])
        });

        let expectation = [
            identity_list_factory(&["Anew"]),
            identity_list_factory(&["Aold", "Anew"]),
        ];
        assert_eq!(ability_lists, expectation);
    }

    #[test]
    fn a_hero_has_the_forms_of_its_abilities_for_items() {
        let game_data = game_data_factory(&[
            ("humanabilityfunc.txt", fixture::SLOT_TEXT),
            (
                "humanabilitystrings.txt",
                "[Aold]\nName=Mount\n[Anew]\nName=Mount\n",
            ),
            ("unitbalance.slk", "unitBalanceID|defType\nHpal|hero"),
            ("unitabilities.slk", "unitAbilID|abilList\nHpal|AInv"),
            (
                "abilitydata.slk",
                "alias|code|race|item\nAInv|AInv|human|0\nAIv1|AInv|human|1",
            ),
        ]);
        let racial_abilities = RacialAbilities::from(&game_data);
        let kinds = [UnitKind::Hero, UnitKind::Soldier];

        let ability_lists = kinds.map(|kind| {
            let abilities = fixture::button_abilities_factory(
                &game_data,
                &racial_abilities,
                &["Aold", "Anew"],
            );
            abilities.select_hero_abilities(kind)
        });

        let expectation = [
            identity_list_factory(&["Anew", "AIv1"]),
            identity_list_factory(&["Anew"]),
        ];
        assert_eq!(ability_lists, expectation);
    }
}
