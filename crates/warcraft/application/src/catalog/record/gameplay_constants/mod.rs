pub mod bonus;
pub mod damage_matrix;

use bonus::agility::AgilityBonusesRecord;
use bonus::intelligence::IntelligenceBonusesRecord;
use bonus::strength::StrengthBonusesRecord;
use damage_matrix::DamageMatrixRecord;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use warcraft_core_balance::{
    AgilityBonuses, DamageMatrix, GameplayConstants, GameplayConstantsBlueprint,
    IntelligenceBonuses, StrengthBonuses,
};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct GameplayConstantsRecord {
    pub strength_bonuses: StrengthBonusesRecord,
    pub intelligence_bonuses: IntelligenceBonusesRecord,
    pub agility_bonuses: AgilityBonusesRecord,
    pub maximum_hero_level: u32,
    pub damage_matrix: DamageMatrixRecord,
}

impl Default for GameplayConstantsRecord {
    fn default() -> Self {
        let constants = GameplayConstants::default();
        Self::from(&constants)
    }
}

impl Layer for GameplayConstantsRecord {
    type Layer = ApplicationLayer;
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

    #[test]
    fn the_gameplay_constants_read_back_from_their_record() {
        let record = GameplayConstantsRecord {
            strength_bonuses: StrengthBonusesRecord {
                attack_bonus: 7,
                hit_point_bonus: 8,
                regeneration_bonus: 7,
            },
            intelligence_bonuses: IntelligenceBonusesRecord {
                mana_bonus: 9,
                regeneration_bonus: 7,
            },
            agility_bonuses: AgilityBonusesRecord {
                defense_bonus: 7,
                attack_speed_bonus: 7,
            },
            maximum_hero_level: 11,
            damage_matrix: DamageMatrixRecord {
                normal_attack: [11, 12, 13, 14, 15, 16, 17, 18],
                pierce_attack: [21, 22, 23, 24, 25, 26, 27, 28],
                siege_attack: [31, 32, 33, 34, 35, 36, 37, 38],
                magic_attack: [41, 42, 43, 44, 45, 46, 47, 48],
                chaos_attack: [51, 52, 53, 54, 55, 56, 57, 58],
                spell_attack: [61, 62, 63, 64, 65, 66, 67, 68],
                hero_attack: [71, 72, 73, 74, 75, 76, 77, 78],
            },
        };

        let counterpart = GameplayConstants::from(record);

        assert_eq!(GameplayConstantsRecord::from(&counterpart), record);
    }
}
