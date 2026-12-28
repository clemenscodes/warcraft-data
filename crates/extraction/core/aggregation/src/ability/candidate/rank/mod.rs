use crate::ability::candidate::origin::AbilityOrigin;
use crate::source::cells::SourceCells;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::objects::object::definition::ability::{
    AbilityClass, MAXIMUM_ABILITY_LEVEL,
};
use extraction_core_record::quantity::Cooldown;

const ITEM_MARK: &str = "1";

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct AbilityRank {
    pub(crate) maximum_level: usize,
    pub(crate) class: AbilityClass,
    pub(crate) cooldowns: [Cooldown; MAXIMUM_ABILITY_LEVEL],
}

impl Layer for AbilityRank {
    type Layer = DomainLayer;
}

impl ValueObject for AbilityRank {}

impl Default for AbilityRank {
    fn default() -> Self {
        Self {
            maximum_level: 1,
            class: AbilityClass::Standard,
            cooldowns: Default::default(),
        }
    }
}

impl From<SourceCells<'_>> for AbilityRank {
    fn from(cells: SourceCells<'_>) -> Self {
        if cells.maybe_text("item") == Some(ITEM_MARK) {
            return Self::default();
        }
        let level_count = cells.maybe_quantity(&["levels"]).unwrap_or(1);
        Self {
            maximum_level: level_count.max(1),
            class: AbilityClass::from(level_count <= 1),
            ..Self::default()
        }
    }
}

impl From<(AbilityOrigin<'_>, SourceCells<'_>)> for AbilityRank {
    fn from((origin, cells): (AbilityOrigin<'_>, SourceCells<'_>)) -> Self {
        match origin {
            AbilityOrigin::HeroRow { ability } => Self {
                maximum_level: ability.maximum_level,
                class: ability.class,
                cooldowns: ability.cooldowns,
            },
            AbilityOrigin::HeroList => Self::from(cells),
            AbilityOrigin::UnitList | AbilityOrigin::Engine => Self::default(),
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

        pub(super) fn hero_game_data_factory() -> GameData {
            let table_text = "alias|levels|item|hero|race|comments|Cool1\n\
                              AHhb|3|0|1|human|Paladin - Holy Light|5\n\
                              AHre|1|0|0\n\
                              Aitm|3|1|0\n\
                              Anol|0|0|0\n\
                              Anon|-|0|0";
            game_data_factory(&[("abilitydata.slk", table_text)])
        }
    }

    #[test]
    fn the_count_of_levels_decides_the_class_of_an_ability_of_a_hero() {
        let game_data = fixture::hero_game_data_factory();
        let identities = ["AHhb", "AHre", "Aitm", "Anol", "Anon"];

        let ranks = identities.map(|identity_text| {
            let cells = SourceCells::from((&game_data, identity_text));
            AbilityRank::from((AbilityOrigin::HeroList, cells))
        });

        let results = ranks.map(|rank| (rank.maximum_level, rank.class));
        let expectation = [
            (3, AbilityClass::Standard),
            (1, AbilityClass::Ultimate),
            (1, AbilityClass::Standard),
            (1, AbilityClass::Ultimate),
            (1, AbilityClass::Ultimate),
        ];
        assert_eq!(results, expectation);
    }

    #[test]
    fn the_row_of_a_hero_states_the_cooldowns() {
        let game_data = fixture::hero_game_data_factory();
        let ability = game_data.hero_abilities.chain_abilities().next().unwrap();
        let origins = [
            AbilityOrigin::HeroRow { ability },
            AbilityOrigin::UnitList,
            AbilityOrigin::Engine,
        ];

        let ranks = origins.map(|origin| AbilityRank::from((origin, SourceCells::default())));

        let hero_rank = AbilityRank {
            maximum_level: 3,
            class: AbilityClass::Standard,
            cooldowns: [5000, 0, 0, 0, 0].map(Cooldown::from),
        };
        let expectation = [hero_rank, AbilityRank::default(), AbilityRank::default()];
        assert_eq!(ranks, expectation);
    }
}
