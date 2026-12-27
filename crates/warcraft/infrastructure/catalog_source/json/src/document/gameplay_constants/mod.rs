pub mod bonus;
pub mod damage_matrix;

use bonus::agility::AgilityBonusesRecord;
use bonus::intelligence::IntelligenceBonusesRecord;
use bonus::strength::StrengthBonusesRecord;
use damage_matrix::DamageMatrixRecord;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_balance::{
    AgilityBonuses, DamageMatrix, GameplayConstants, GameplayConstantsBlueprint,
    IntelligenceBonuses, StrengthBonuses,
};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GameplayConstantsRecord {
    pub strength_bonuses: StrengthBonusesRecord,
    pub intelligence_bonuses: IntelligenceBonusesRecord,
    pub agility_bonuses: AgilityBonusesRecord,
    pub maximum_hero_level: u32,
    pub damage_matrix: DamageMatrixRecord,
}

impl Layer for GameplayConstantsRecord {
    type Layer = InfrastructureLayer;
}

impl From<&GameplayConstants> for GameplayConstantsRecord {
    fn from(constants: &GameplayConstants) -> Self {
        let strength_bonuses = constants.strength_bonuses();
        let intelligence_bonuses = constants.intelligence_bonuses();
        let agility_bonuses = constants.agility_bonuses();
        let damage_matrix = constants.damage_matrix();
        Self {
            strength_bonuses: StrengthBonusesRecord::from(strength_bonuses),
            intelligence_bonuses: IntelligenceBonusesRecord::from(intelligence_bonuses),
            agility_bonuses: AgilityBonusesRecord::from(agility_bonuses),
            maximum_hero_level: constants.maximum_hero_level(),
            damage_matrix: DamageMatrixRecord::from(damage_matrix),
        }
    }
}

impl From<GameplayConstantsRecord> for GameplayConstants {
    fn from(record: GameplayConstantsRecord) -> Self {
        let GameplayConstantsRecord {
            strength_bonuses,
            intelligence_bonuses,
            agility_bonuses,
            maximum_hero_level,
            damage_matrix,
        } = record;
        Self::from(GameplayConstantsBlueprint {
            strength_bonuses: StrengthBonuses::from(strength_bonuses),
            intelligence_bonuses: IntelligenceBonuses::from(intelligence_bonuses),
            agility_bonuses: AgilityBonuses::from(agility_bonuses),
            maximum_hero_level,
            damage_matrix: DamageMatrix::from(damage_matrix),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use warcraft_core_balance::{DamageEffectiveness, DamageMatrixBlueprint};
    use warcraft_core_quantity::Multiplier;

    #[test]
    fn the_gameplay_constants_read_back_from_the_text_of_their_record() {
        let multiplier = Multiplier::from(7);
        let damage_matrix = DamageMatrix::from(DamageMatrixBlueprint {
            normal_attack: DamageEffectiveness::from([multiplier; 8]),
            ..DamageMatrixBlueprint::default()
        });
        let constants = GameplayConstants::from(GameplayConstantsBlueprint {
            strength_bonuses: StrengthBonuses::from((multiplier, 8, multiplier)),
            intelligence_bonuses: IntelligenceBonuses::from((9, multiplier)),
            agility_bonuses: AgilityBonuses::from((multiplier, multiplier)),
            maximum_hero_level: 11,
            damage_matrix,
        });
        let record = GameplayConstantsRecord::from(&constants);

        let text = serde_json::to_string(&record).unwrap();

        let text_record: GameplayConstantsRecord = serde_json::from_str(&text).unwrap();
        assert_eq!(GameplayConstants::from(text_record), constants);
    }
}
