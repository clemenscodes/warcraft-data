use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use warcraft_core_balance::AgilityBonuses;
use warcraft_core_quantity::Multiplier;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct AgilityBonusesRecord {
    pub defense_bonus: u32,
    pub attack_speed_bonus: u32,
}

impl Layer for AgilityBonusesRecord {
    type Layer = ApplicationLayer;
}

impl From<AgilityBonuses> for AgilityBonusesRecord {
    fn from(bonuses: AgilityBonuses) -> Self {
        Self {
            defense_bonus: bonuses.defense_bonus().thousandth_count(),
            attack_speed_bonus: bonuses.attack_speed_bonus().thousandth_count(),
        }
    }
}

impl From<AgilityBonusesRecord> for AgilityBonuses {
    fn from(record: AgilityBonusesRecord) -> Self {
        let AgilityBonusesRecord {
            defense_bonus,
            attack_speed_bonus,
        } = record;
        let defense_bonus = Multiplier::from(defense_bonus);
        let attack_speed_multiplier = Multiplier::from(attack_speed_bonus);
        Self::from((defense_bonus, attack_speed_multiplier))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_record_of_a_bonus_of_agility_converts_into_its_counterpart_of_the_core() {
        let record = AgilityBonusesRecord {
            defense_bonus: 300,
            attack_speed_bonus: 20,
        };

        let counterpart = AgilityBonuses::from(record);

        let expectation = AgilityBonuses::from((Multiplier::from(300), Multiplier::from(20)));
        assert_eq!(counterpart, expectation);
    }
}
