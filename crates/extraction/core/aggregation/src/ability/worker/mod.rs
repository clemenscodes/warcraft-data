use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::objects::object::definition::unit::UnitKind;
use extraction_core_record::race::Race;
use extraction_core_rule::game_data::GameData;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct WorkerAbility {
    pub(crate) race: Race,
    pub(crate) identity_text: &'static str,
    pub(crate) name: &'static str,
}

impl Layer for WorkerAbility {
    type Layer = DomainLayer;
}

impl ValueObject for WorkerAbility {}

impl WorkerAbility {
    const ABILITIES: [Self; 4] = [
        Self {
            race: Race::Human,
            identity_text: "AHbu",
            name: "Build Structure",
        },
        Self {
            race: Race::Orc,
            identity_text: "AObu",
            name: "Build Structure",
        },
        Self {
            race: Race::NightElf,
            identity_text: "AEbu",
            name: "Create Building",
        },
        Self {
            race: Race::Undead,
            identity_text: "AUbu",
            name: "Summon Building",
        },
    ];

    pub(crate) fn select_abilities(game_data: &GameData) -> impl Iterator<Item = Self> {
        Self::ABILITIES.into_iter().filter(|ability| {
            (&game_data.unit_balances).into_iter().any(|(_, balance)| {
                balance.race == ability.race && balance.kind == UnitKind::Worker
            })
        })
    }

    pub(crate) fn maybe_name(identity_text: &str) -> Option<&'static str> {
        Self::ABILITIES
            .into_iter()
            .find(|ability| ability.identity_text == identity_text)
            .map(|ability| ability.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::tests::fixture::game_data_factory;
    use alloc::vec::Vec;

    #[test]
    fn a_race_with_a_worker_has_an_ability_of_construction() {
        let table_text = "unitBalanceID|defType\nhpea|medium\nOgrh|hero";
        let game_data = game_data_factory(&[("unitbalance.slk", table_text)]);

        let identities: Vec<&str> = WorkerAbility::select_abilities(&game_data)
            .map(|ability| ability.identity_text)
            .collect();

        assert_eq!(identities, ["AHbu"]);
    }

    #[test]
    fn an_ability_of_construction_has_a_name() {
        let identities = ["AHbu", "AObu", "AEbu", "AUbu", "Adef"];

        let names = identities.map(WorkerAbility::maybe_name);

        let expectation = [
            Some("Build Structure"),
            Some("Build Structure"),
            Some("Create Building"),
            Some("Summon Building"),
            None,
        ];
        assert_eq!(names, expectation);
    }
}
