mod button;

use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use button::TalentButton;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::identity::RecordIdentity;
use extraction_core_record::talent::TalentRecord;
use extraction_core_rule::ability::mechanic::AbilityMechanic;
use extraction_core_rule::game_data::GameData;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct Talents {
    records: Vec<TalentRecord>,
}

impl Layer for Talents {
    type Layer = DomainLayer;
}

impl ValueObject for Talents {}

impl Talents {
    pub(crate) fn records(self) -> Vec<TalentRecord> {
        self.records
    }

    fn maybe_code<'source>(
        game_data: &'source GameData,
        ability: &RecordIdentity,
    ) -> Option<&'source RecordIdentity> {
        let ability_mechanics = &game_data.ability_mechanics;
        ability_mechanics
            .maybe_entry(ability.text())
            .and_then(|mechanic| mechanic.code.as_ref())
    }

    fn maybe_only_ability<'source>(
        abilities: impl Iterator<Item = &'source RecordIdentity>,
    ) -> Option<&'source RecordIdentity> {
        let candidates: Vec<&RecordIdentity> = abilities.collect();
        match candidates.as_slice() {
            [ability] => Some(ability),
            _ => None,
        }
    }

    fn maybe_base_ability<'source>(
        game_data: &'source GameData,
        hero_abilities: &BTreeSet<&'source RecordIdentity>,
        talent: &RecordIdentity,
        mechanic: &AbilityMechanic,
    ) -> Option<&'source RecordIdentity> {
        let button = TalentButton::maybe_button(game_data, talent)?;
        let candidates: Vec<&RecordIdentity> = hero_abilities
            .iter()
            .copied()
            .filter(|ability| {
                TalentButton::maybe_button(game_data, ability).as_ref() == Some(&button)
            })
            .collect();
        let code = mechanic.code.as_ref();
        let select_abilities = || candidates.iter().copied();
        let base_ability = select_abilities().find(|ability| Some(*ability) == code);
        let code_abilities = select_abilities()
            .filter(|ability| code.is_some() && Self::maybe_code(game_data, ability) == code);
        base_ability
            .or_else(|| Self::maybe_only_ability(code_abilities))
            .or_else(|| Self::maybe_only_ability(select_abilities()))
    }
}

impl From<&GameData> for Talents {
    fn from(game_data: &GameData) -> Self {
        let hero_abilities: BTreeSet<&RecordIdentity> = (&game_data.unit_skills)
            .into_iter()
            .flat_map(|(_, skills)| &skills.hero_abilities)
            .collect();
        let records = (&game_data.ability_mechanics)
            .into_iter()
            .filter(|(_, mechanic)| mechanic.talent_flag)
            .map(|(identity_text, mechanic)| {
                (RecordIdentity::from(identity_text.as_str()), mechanic)
            })
            .filter(|(talent, _)| !hero_abilities.contains(talent))
            .filter_map(|(talent, mechanic)| {
                let base_ability = Self::maybe_base_ability(
                    game_data,
                    &hero_abilities,
                    &talent,
                    mechanic,
                );
                base_ability.cloned().map(|base_ability| TalentRecord {
                    talent,
                    base_ability,
                })
            })
            .collect();
        Self { records }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::tests::fixture::game_data_factory;
    use alloc::format;
    use alloc::string::String;

    #[test]
    fn a_talent_belongs_to_the_ability_with_its_button() {
        let mark = "|1|x talent 1";
        let ability_table = format!(
            "alias|code|hero|comments\n\
             AHwc|AHwc\nAOwc|AHwc\nACwc|ACwc\nAHgh|AHgh\nAHws|AHgh\n\
             AHw1|AHwc{mark}\nAHw2|AOwc{mark}\nAHw3|AHsh{mark}\nAHg1|AHsh{mark}\n\
             AHg2|AHgh{mark}\nAHn1|AHwc{mark}\nAHn2||1|x talent 2\nAHgt|AHgh{mark}"
        );
        let button_text = "[AHwc]\nButtonpos=0,2\n[AHw1]\nButtonpos=0,2\n\
                             [AOwc]\nButtonpos=0,2\n[AHw3]\nButtonpos=0,2\n\
                             [AHgh]\nButtonpos=1,2\n[AHg1]\nButtonpos=1,2\n\
                             [AHg2]\nButtonpos=2,2\n[AHws]\nButtonpos=2,2\n\
                             [ACwc]\nButtonpos=2,2\n[AHn2]\nButtonpos=3,2\n";
        let identities = [
            "AHwc", "AOwc", "ACwc", "AHgh", "AHws", "AHw1", "AHw3", "AHg1", "AHg2", "AHn2",
        ];
        let icon_text: String = identities
            .into_iter()
            .map(|identity_text| format!("[{identity_text}]\nArt=a.blp\n"))
            .collect();
        let game_data = game_data_factory(&[
            ("abilitydata.slk", ability_table.as_str()),
            ("humanabilityfunc.txt", button_text),
            ("abilityskin.txt", icon_text.as_str()),
            (
                "unitabilities.slk",
                "unitAbilID|heroAbilList\nHpal|AHwc,AOwc,ACwc,AHgh,AHws,AHgt",
            ),
        ]);

        let records = Talents::from(&game_data).records();

        let results: Vec<(&str, &str)> = records
            .iter()
            .map(|record| (record.talent.text(), record.base_ability.text()))
            .collect();
        assert_eq!(
            results,
            [("AHg1", "AHgh"), ("AHg2", "AHws"), ("AHw1", "AHwc")]
        );
    }
}
