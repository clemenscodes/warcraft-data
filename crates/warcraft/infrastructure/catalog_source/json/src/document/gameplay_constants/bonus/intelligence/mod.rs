use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_balance::IntelligenceBonuses;
use warcraft_core_quantity::Multiplier;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct IntelligenceBonusesRecord {
    pub mana_bonus: u32,
    pub regeneration_bonus: u32,
}

impl Layer for IntelligenceBonusesRecord {
    type Layer = InfrastructureLayer;
}

impl From<IntelligenceBonuses> for IntelligenceBonusesRecord {
    fn from(bonuses: IntelligenceBonuses) -> Self {
        Self {
            mana_bonus: bonuses.mana_bonus(),
            regeneration_bonus: bonuses.regeneration_bonus().thousandth_count(),
        }
    }
}

impl From<IntelligenceBonusesRecord> for IntelligenceBonuses {
    fn from(record: IntelligenceBonusesRecord) -> Self {
        let IntelligenceBonusesRecord {
            mana_bonus,
            regeneration_bonus,
        } = record;
        let regeneration_multiplier = Multiplier::from(regeneration_bonus);
        Self::from((mana_bonus, regeneration_multiplier))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bonuses_of_intelligence_reads_from_its_text() {
        let text = r#"{"mana_bonus":15,"regeneration_bonus":50}"#;
        let regeneration_bonus = Multiplier::from(50);
        let definition = IntelligenceBonuses::from((15, regeneration_bonus));

        let record: IntelligenceBonusesRecord = serde_json::from_str(text).unwrap();

        assert_eq!(IntelligenceBonuses::from(record), definition);
    }

    #[test]
    fn the_bonuses_of_intelligence_serializes_as_its_text() {
        let regeneration_bonus = Multiplier::from(50);
        let definition = IntelligenceBonuses::from((15, regeneration_bonus));

        let record = IntelligenceBonusesRecord::from(definition);

        let text = serde_json::to_string(&record).unwrap();
        assert_eq!(text, r#"{"mana_bonus":15,"regeneration_bonus":50}"#);
    }
}
