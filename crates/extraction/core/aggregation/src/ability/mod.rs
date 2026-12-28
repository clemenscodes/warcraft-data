pub(crate) mod button;
pub(crate) mod slot;
pub(crate) mod text_search;

mod candidate;
mod worker;

use crate::racial_ability::RacialAbilities;
use crate::source::ObjectSource;
use alloc::vec::Vec;
use candidate::AbilityCandidate;
use candidate::origin::AbilityOrigin;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::identity::RecordIdentity;
use extraction_core_record::objects::ObjectRecords;
use extraction_core_record::race::Race;
use extraction_core_rule::game_data::GameData;
use extraction_core_rule::race_prefix::RacePrefix;
use worker::WorkerAbility;

pub(crate) const PURCHASE_ABILITY: &str = "Apit";
pub(crate) const SELECTION_ABILITY: &str = "Anei";

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct AbilityObjects {
    records: ObjectRecords,
}

impl Layer for AbilityObjects {
    type Layer = DomainLayer;
}

impl ValueObject for AbilityObjects {}

impl AbilityObjects {
    pub(crate) fn records(self) -> ObjectRecords {
        self.records
    }

    pub(crate) fn has_file_ability(&self) -> bool {
        (&self.records)
            .into_iter()
            .any(|(identity, _)| WorkerAbility::maybe_name(identity.text()).is_none())
    }

    fn compose_hero_abilities(game_data: &GameData) -> ObjectRecords {
        game_data
            .hero_abilities
            .chain_abilities()
            .filter_map(|ability| {
                let candidate = AbilityCandidate {
                    source: ObjectSource {
                        game_data,
                        identity_text: ability.identity.text(),
                    },
                    race: Some(ability.race),
                    origin: AbilityOrigin::HeroRow { ability },
                };
                candidate.maybe_draft()
            })
            .collect()
    }

    fn list_unit_abilities(game_data: &GameData) -> impl Iterator<Item = AbilityCandidate<'_>> {
        (&game_data.unit_skills)
            .into_iter()
            .flat_map(move |(unit_text, skills)| {
                let race_prefix = RacePrefix::try_from(unit_text.as_str());
                let race = race_prefix.map_or(None, |race_prefix| Some(race_prefix.race()));
                let hero_abilities = &skills.hero_abilities;
                (&skills.abilities)
                    .into_iter()
                    .chain(hero_abilities)
                    .map(move |identity| {
                        let is_hero_ability = hero_abilities
                            .into_iter()
                            .any(|hero_ability| hero_ability == identity);
                        AbilityCandidate {
                            source: ObjectSource {
                                game_data,
                                identity_text: identity.text(),
                            },
                            race,
                            origin: if is_hero_ability {
                                AbilityOrigin::HeroList
                            } else {
                                AbilityOrigin::UnitList
                            },
                        }
                    })
            })
    }

    fn list_engine_abilities(game_data: &GameData) -> impl Iterator<Item = AbilityCandidate<'_>> {
        let racial_abilities = RacialAbilities::from(game_data);
        let worker_abilities = WorkerAbility::select_abilities(game_data)
            .map(|ability| (ability.identity_text, ability.race));
        let engine_abilities: Vec<(&str, Race)> = racial_abilities
            .into_iter()
            .chain(Self::maybe_selection_race(game_data).map(|race| (SELECTION_ABILITY, race)))
            .chain(worker_abilities)
            .collect();
        engine_abilities
            .into_iter()
            .map(move |(identity_text, race)| AbilityCandidate {
                source: ObjectSource {
                    game_data,
                    identity_text,
                },
                race: Some(race),
                origin: AbilityOrigin::Engine,
            })
    }

    fn maybe_selection_race(game_data: &GameData) -> Option<Race> {
        let purchase_ability = RecordIdentity::from(PURCHASE_ABILITY);
        (&game_data.unit_balances)
            .into_iter()
            .filter(|(unit_text, _)| {
                let skills = game_data.unit_skills.maybe_entry(unit_text);
                skills
                    .into_iter()
                    .flat_map(|skills| &skills.abilities)
                    .any(|ability| *ability == purchase_ability)
            })
            .map(|(_, balance)| balance.race)
            .min()
    }

    fn append_abilities<'source>(
        records: ObjectRecords,
        candidates: impl Iterator<Item = AbilityCandidate<'source>>,
    ) -> ObjectRecords {
        candidates.fold(records, |records, candidate| {
            let identity = candidate.source.identity();
            if records.maybe_object(&identity).is_some() {
                records
            } else {
                records + candidate.maybe_draft().into_iter().collect()
            }
        })
    }
}

impl From<&GameData> for AbilityObjects {
    fn from(game_data: &GameData) -> Self {
        let hero_records = Self::compose_hero_abilities(game_data);
        let unit_abilities = Self::list_unit_abilities(game_data);
        let unit_records = Self::append_abilities(hero_records, unit_abilities);
        let engine_abilities = Self::list_engine_abilities(game_data);
        let records = Self::append_abilities(unit_records, engine_abilities);
        Self { records }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::tests::fixture::game_data_factory;
    use alloc::string::String;
    use extraction_core_record::objects::object::definition::DefinitionRecord;

    #[test]
    fn heroes_units_and_the_engine_contribute_abilities() {
        let ability_table = "alias|code|levels|hero|race|comments|item\n\
                             AHhb|AHhb|3|1|human|Paladin - Holy Light|0\n\
                             AInv|AInv|1|0|human|Inventory|0\n\
                             AIv1|AInv|1|0|human|Inventory|1";
        let ability_text = "[AHhb]\nName=Holy Light\n[AHds]\nName=Shield\n[AInv]\nName=Bag\n\
                            [Apit]\nName=Shop\n[AIv1]\nName=Item Bag\n[Anei]\nName=Select User\n";
        let game_data = game_data_factory(&[
            ("abilitydata.slk", ability_table),
            ("humanabilitystrings.txt", ability_text),
            (
                "unitbalance.slk",
                "unitBalanceID|defType\nHpal|hero\nhpea|medium",
            ),
            (
                "unitabilities.slk",
                "unitAbilID|abilList|heroAbilList\nHpal|AInv|AHhb,AHds\nhpea|Apit,Anon\nxxxx|AInv",
            ),
        ]);

        let records = AbilityObjects::from(&game_data).records();

        let results: Vec<(&str, &[String], usize)> = (&records)
            .into_iter()
            .flat_map(|(identity, record)| match &record.definition {
                DefinitionRecord::Ability { ability } => Some((
                    identity.text(),
                    record.icons.as_slice(),
                    ability.maximum_level,
                )),
                _ => None,
            })
            .collect();
        let hero_icons = [String::new()];
        let expectation = [
            ("AHbu", &[][..], 1),
            ("AHds", &[], 1),
            ("AHhb", &hero_icons, 3),
            ("AInv", &[], 1),
            ("AIv1", &[], 1),
            ("Anei", &[], 1),
            ("Apit", &[], 1),
        ];
        assert_eq!(results, expectation);
    }
}
