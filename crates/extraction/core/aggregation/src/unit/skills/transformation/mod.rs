use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::identity::RecordIdentity;
use extraction_core_rule::ability::mechanic::AbilityMechanic;
use extraction_core_rule::game_data::GameData;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct Transformation {
    pub(crate) ability: RecordIdentity,
    pub(crate) source_unit: RecordIdentity,
}

impl Layer for Transformation {
    type Layer = DomainLayer;
}

impl ValueObject for Transformation {}

impl Transformation {
    pub(crate) fn maybe_transformation(
        game_data: &GameData,
        target_unit: &RecordIdentity,
    ) -> Option<Self> {
        (&game_data.ability_mechanics)
            .into_iter()
            .find_map(|(ability_text, mechanic)| {
                let ability = RecordIdentity::from(ability_text.as_str());
                let former_unit = Self::maybe_former_unit(mechanic, target_unit);
                let source_unit = former_unit.or_else(|| {
                    Self::maybe_morph_source(game_data, &ability, mechanic, target_unit)
                });
                source_unit.map(|source_unit| Self {
                    ability,
                    source_unit,
                })
            })
    }

    fn maybe_former_unit(
        mechanic: &AbilityMechanic,
        target_unit: &RecordIdentity,
    ) -> Option<RecordIdentity> {
        let source_unit = mechanic.source_unit.clone();
        source_unit.filter(|_| mechanic.target_unit.as_ref() == Some(target_unit))
    }

    fn maybe_morph_source(
        game_data: &GameData,
        ability: &RecordIdentity,
        mechanic: &AbilityMechanic,
        target_unit: &RecordIdentity,
    ) -> Option<RecordIdentity> {
        let lists_ability = |unit_text: &str| {
            let skills = game_data.unit_skills.maybe_entry(unit_text);
            skills
                .into_iter()
                .flat_map(|skills| &skills.abilities)
                .any(|counterpart| counterpart == ability)
        };
        let has_morph = mechanic.morph_unit.as_ref() == Some(target_unit)
            && lists_ability(target_unit.text());
        (&game_data.unit_skills)
            .into_iter()
            .filter(|(unit_text, _)| has_morph && lists_ability(unit_text))
            .map(|(unit_text, _)| RecordIdentity::from(unit_text.as_str()))
            .find(|unit| unit != target_unit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::tests::fixture::game_data_factory;

    mod fixture {
        use super::*;

        pub(super) fn transformation_factory(
            ability_table: &str,
            skill_table: &str,
        ) -> Option<Transformation> {
            let game_data = game_data_factory(&[
                ("abilitydata.slk", ability_table),
                ("unitabilities.slk", skill_table),
            ]);
            let target_unit = RecordIdentity::from("hmil");
            Transformation::maybe_transformation(&game_data, &target_unit)
        }
    }

    #[test]
    fn an_ability_that_replaces_a_unit_names_its_source() {
        let ability_table = "alias|code|DataA1|DataB1\nAmic|Amic|hpea|hmil";

        let transformation = fixture::transformation_factory(ability_table, "unitAbilID");

        let expectation = Transformation {
            ability: RecordIdentity::from("Amic"),
            source_unit: RecordIdentity::from("hpea"),
        };
        assert_eq!(transformation, Some(expectation));
    }

    #[test]
    fn a_morph_has_its_source_in_the_other_unit_with_the_ability() {
        let ability_table = "alias|code|UnitID1\nAmil|Amil|hmil";
        let skill_table = "unitAbilID|abilList\nhfoo|Adef\nhmil|Amil\nhpea|Amil";

        let transformation = fixture::transformation_factory(ability_table, skill_table);

        let expectation = Transformation {
            ability: RecordIdentity::from("Amil"),
            source_unit: RecordIdentity::from("hpea"),
        };
        assert_eq!(transformation, Some(expectation));
    }

    #[test]
    fn a_unit_that_is_summoned_is_no_transformation() {
        let ability_table = "alias|code|UnitID1\nAmil|Amil|hmil";
        let skill_table = "unitAbilID|abilList\nhmil|Adef\nhpea|Amil";

        let transformation = fixture::transformation_factory(ability_table, skill_table);

        assert_eq!(transformation, None);
    }
}
