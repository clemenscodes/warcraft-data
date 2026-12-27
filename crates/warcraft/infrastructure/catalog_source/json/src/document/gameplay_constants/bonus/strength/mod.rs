use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_balance::StrengthBonuses;
use warcraft_core_quantity::Multiplier;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StrengthBonusesRecord {
    pub attack_bonus: u32,
    pub hit_point_bonus: u32,
    pub regeneration_bonus: u32,
}

impl Layer for StrengthBonusesRecord {
    type Layer = InfrastructureLayer;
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
    fn the_bonuses_of_strength_reads_from_its_text() {
        let text = r#"{"attack_bonus":1000,"hit_point_bonus":25,"regeneration_bonus":50}"#;
        let attack_bonus = Multiplier::from(1000);
        let regeneration_bonus = Multiplier::from(50);
        let definition = StrengthBonuses::from((attack_bonus, 25, regeneration_bonus));

        let record: StrengthBonusesRecord = serde_json::from_str(text).unwrap();

        assert_eq!(StrengthBonuses::from(record), definition);
    }

    #[test]
    fn the_bonuses_of_strength_serializes_as_its_text() {
        let attack_bonus = Multiplier::from(1000);
        let regeneration_bonus = Multiplier::from(50);
        let definition = StrengthBonuses::from((attack_bonus, 25, regeneration_bonus));

        let record = StrengthBonusesRecord::from(definition);

        let text = serde_json::to_string(&record).unwrap();
        assert_eq!(
            text,
            r#"{"attack_bonus":1000,"hit_point_bonus":25,"regeneration_bonus":50}"#
        );
    }
}
