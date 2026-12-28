use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use warcraft_core_balance::StrengthBonuses;
use warcraft_core_quantity::Multiplier;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct StrengthBonusesRecord {
    pub attack_bonus: u32,
    pub hit_point_bonus: u32,
    pub regeneration_bonus: u32,
}

impl Layer for StrengthBonusesRecord {
    type Layer = ApplicationLayer;
}

impl From<StrengthBonuses> for StrengthBonusesRecord {
    fn from(bonuses: StrengthBonuses) -> Self {
        Self {
            attack_bonus: bonuses.attack_bonus().thousandth_count(),
            hit_point_bonus: bonuses.hit_point_bonus(),
            regeneration_bonus: bonuses.regeneration_bonus().thousandth_count(),
        }
    }
}

impl From<StrengthBonusesRecord> for StrengthBonuses {
    fn from(record: StrengthBonusesRecord) -> Self {
        let StrengthBonusesRecord {
            attack_bonus,
            hit_point_bonus,
            regeneration_bonus,
        } = record;
        let attack_multiplier = Multiplier::from(attack_bonus);
        let regeneration_multiplier = Multiplier::from(regeneration_bonus);
        Self::from((attack_multiplier, hit_point_bonus, regeneration_multiplier))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_record_of_a_bonus_of_strength_converts_into_its_counterpart_of_the_core() {
        let record = StrengthBonusesRecord {
            attack_bonus: 1000,
            hit_point_bonus: 25,
            regeneration_bonus: 50,
        };

        let counterpart = StrengthBonuses::from(record);

        let expectation = StrengthBonuses::from((Multiplier::from(1000), 25, Multiplier::from(50)));
        assert_eq!(counterpart, expectation);
    }
}
