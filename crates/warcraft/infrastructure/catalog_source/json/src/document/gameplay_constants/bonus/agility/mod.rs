use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_balance::AgilityBonuses;
use warcraft_core_quantity::Multiplier;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AgilityBonusesRecord {
    pub defense_bonus: u32,
    pub attack_speed_bonus: u32,
}

impl Layer for AgilityBonusesRecord {
    type Layer = InfrastructureLayer;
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
    fn the_bonuses_of_agility_reads_from_its_text() {
        let text = r#"{"defense_bonus":300,"attack_speed_bonus":20}"#;
        let defense_bonus = Multiplier::from(300);
        let attack_speed_bonus = Multiplier::from(20);
        let definition = AgilityBonuses::from((defense_bonus, attack_speed_bonus));

        let record: AgilityBonusesRecord = serde_json::from_str(text).unwrap();

        assert_eq!(AgilityBonuses::from(record), definition);
    }

    #[test]
    fn the_bonuses_of_agility_serializes_as_its_text() {
        let defense_bonus = Multiplier::from(300);
        let attack_speed_bonus = Multiplier::from(20);
        let definition = AgilityBonuses::from((defense_bonus, attack_speed_bonus));

        let record = AgilityBonusesRecord::from(definition);

        let text = serde_json::to_string(&record).unwrap();
        assert_eq!(text, r#"{"defense_bonus":300,"attack_speed_bonus":20}"#);
    }
}
