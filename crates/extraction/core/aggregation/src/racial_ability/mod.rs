use crate::source::cells::SourceCells;
use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::identity::RecordIdentity;
use extraction_core_record::objects::object::definition::unit::UnitKind;
use extraction_core_record::race::Race;
use extraction_core_rule::game_data::GameData;

const ITEM_MARK: &str = "1";
const CREEP_RACE: &str = "creeps";

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct RacialAbilities<'source> {
    abilities: Vec<(&'source str, Race)>,
}

impl Layer for RacialAbilities<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for RacialAbilities<'_> {}

impl<'source> RacialAbilities<'source> {
    pub(crate) fn select_abilities(&self, race: Race) -> impl Iterator<Item = RecordIdentity> {
        self.abilities
            .iter()
            .filter(move |(_, ability_race)| *ability_race == race)
            .map(|(identity_text, _)| RecordIdentity::from(*identity_text))
    }

    fn select_hero_codes(game_data: &GameData, race: Race) -> BTreeSet<RecordIdentity> {
        let race_text = match race {
            Race::Human | Race::NightElf | Race::Orc | Race::Undead => race.slug(),
            Race::Neutral => CREEP_RACE,
        };
        (&game_data.unit_balances)
            .into_iter()
            .filter(|(_, balance)| balance.race == race && balance.kind == UnitKind::Hero)
            .flat_map(|(hero_text, _)| game_data.unit_skills.maybe_entry(hero_text))
            .flat_map(|skills| &skills.abilities)
            .map(|ability| SourceCells::from((game_data, ability.text())))
            .filter(|cells| {
                let ability_race = cells.maybe_text("race").unwrap_or_default();
                ability_race.trim().eq_ignore_ascii_case(race_text)
            })
            .flat_map(|cells| cells.maybe_text("code"))
            .map(|code| RecordIdentity::from(code.trim()))
            .collect()
    }

    fn list_abilities(
        game_data: &'source GameData,
        race: Race,
    ) -> impl Iterator<Item = (&'source str, Race)> {
        let hero_codes = Self::select_hero_codes(game_data, race);
        (&game_data.object_cells)
            .into_iter()
            .filter(|(_, cells)| cells.maybe_cell("item") == Some(ITEM_MARK))
            .filter(move |(_, cells)| {
                let code = cells.maybe_cell("code").map(RecordIdentity::from);
                code.is_some_and(|code| hero_codes.contains(&code))
            })
            .map(move |(identity_text, _)| (identity_text.as_str(), race))
    }
}

impl<'source> From<&'source GameData> for RacialAbilities<'source> {
    fn from(game_data: &'source GameData) -> Self {
        let abilities = Race::RACES
            .into_iter()
            .flat_map(|race| Self::list_abilities(game_data, race))
            .collect();
        Self { abilities }
    }
}

impl<'source> IntoIterator for RacialAbilities<'source> {
    type Item = (&'source str, Race);
    type IntoIter = vec::IntoIter<(&'source str, Race)>;

    fn into_iter(self) -> Self::IntoIter {
        self.abilities.into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::tests::fixture::game_data_factory;

    #[test]
    fn a_race_has_the_forms_of_the_abilities_of_its_heroes_for_items() {
        let balance_table = "unitBalanceID|defType\nHpal|hero\nNbrn|hero\nhfoo|medium";
        let skill_table = "unitAbilID|abilList\nHpal|AInv,Aloc\nNbrn|ANsi\nhfoo|Adef";
        let ability_table = "alias|code|race|item\n\
                             AInv|AInv|human|0\n\
                             Aloc|Aloc|other|0\n\
                             ANsi|ANsi|creeps|0\n\
                             Adef|Adef|human|0\n\
                             AIv1|AInv|human|1\n\
                             AIl1|Aloc|human|1\n\
                             AIs1|ANsi|other|1\n\
                             AId1|Adef|human|1";
        let game_data = game_data_factory(&[
            ("unitbalance.slk", balance_table),
            ("unitabilities.slk", skill_table),
            ("abilitydata.slk", ability_table),
        ]);

        let racial_abilities = RacialAbilities::from(&game_data);

        let human_abilities: Vec<RecordIdentity> = racial_abilities
            .select_abilities(Race::Human)
            .collect();
        let abilities: Vec<(&str, Race)> = racial_abilities.into_iter().collect();
        assert_eq!(human_abilities, [RecordIdentity::from("AIv1")]);
        assert_eq!(abilities, [("AIv1", Race::Human), ("AIs1", Race::Neutral)]);
    }
}
