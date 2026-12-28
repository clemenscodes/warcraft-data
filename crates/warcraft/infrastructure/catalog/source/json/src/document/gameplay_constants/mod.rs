pub mod bonus;
pub mod damage_matrix;

use bonus::agility::AgilityBonusesDocument;
use bonus::intelligence::IntelligenceBonusesDocument;
use bonus::strength::StrengthBonusesDocument;
use damage_matrix::DamageMatrixDocument;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::catalog::record::gameplay_constants::GameplayConstantsRecord;
use warcraft_application::catalog::record::gameplay_constants::bonus::agility::AgilityBonusesRecord;
use warcraft_application::catalog::record::gameplay_constants::bonus::intelligence::IntelligenceBonusesRecord;
use warcraft_application::catalog::record::gameplay_constants::bonus::strength::StrengthBonusesRecord;
use warcraft_application::catalog::record::gameplay_constants::damage_matrix::DamageMatrixRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GameplayConstantsDocument {
    pub strength_bonuses: StrengthBonusesDocument,
    pub intelligence_bonuses: IntelligenceBonusesDocument,
    pub agility_bonuses: AgilityBonusesDocument,
    pub maximum_hero_level: u32,
    pub damage_matrix: DamageMatrixDocument,
}

impl Layer for GameplayConstantsDocument {
    type Layer = InfrastructureLayer;
}

impl From<GameplayConstantsRecord> for GameplayConstantsDocument {
    fn from(record: GameplayConstantsRecord) -> Self {
        let GameplayConstantsRecord {
            strength_bonuses,
            intelligence_bonuses,
            agility_bonuses,
            maximum_hero_level,
            damage_matrix,
        } = record;
        Self {
            strength_bonuses: StrengthBonusesDocument::from(strength_bonuses),
            intelligence_bonuses: IntelligenceBonusesDocument::from(intelligence_bonuses),
            agility_bonuses: AgilityBonusesDocument::from(agility_bonuses),
            maximum_hero_level,
            damage_matrix: DamageMatrixDocument::from(damage_matrix),
        }
    }
}

impl From<GameplayConstantsDocument> for GameplayConstantsRecord {
    fn from(document: GameplayConstantsDocument) -> Self {
        let GameplayConstantsDocument {
            strength_bonuses,
            intelligence_bonuses,
            agility_bonuses,
            maximum_hero_level,
            damage_matrix,
        } = document;
        Self {
            strength_bonuses: StrengthBonusesRecord::from(strength_bonuses),
            intelligence_bonuses: IntelligenceBonusesRecord::from(intelligence_bonuses),
            agility_bonuses: AgilityBonusesRecord::from(agility_bonuses),
            maximum_hero_level,
            damage_matrix: DamageMatrixRecord::from(damage_matrix),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOCUMENT_TEXT: &str = r#"{"strength_bonuses":{"attack_bonus":7,"hit_point_bonus":8,"regeneration_bonus":7},"intelligence_bonuses":{"mana_bonus":9,"regeneration_bonus":7},"agility_bonuses":{"defense_bonus":7,"attack_speed_bonus":7},"maximum_hero_level":11,"damage_matrix":{"normal_attack":[11,12,13,14,15,16,17,18],"pierce_attack":[21,22,23,24,25,26,27,28],"siege_attack":[31,32,33,34,35,36,37,38],"magic_attack":[41,42,43,44,45,46,47,48],"chaos_attack":[51,52,53,54,55,56,57,58],"spell_attack":[61,62,63,64,65,66,67,68],"hero_attack":[71,72,73,74,75,76,77,78]}}"#;

    mod fixture {
        use super::*;

        pub(super) fn record_factory() -> GameplayConstantsRecord {
            GameplayConstantsRecord {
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
            }
        }
    }

    #[test]
    fn a_document_of_the_constants_reads_from_its_text() {
        let record = fixture::record_factory();

        let document: GameplayConstantsDocument = serde_json::from_str(DOCUMENT_TEXT).unwrap();

        assert_eq!(GameplayConstantsRecord::from(document), record);
    }

    #[test]
    fn a_document_of_the_constants_serializes_as_its_text() {
        let record = fixture::record_factory();

        let document = GameplayConstantsDocument::from(record);

        let text = serde_json::to_string(&document).unwrap();
        assert_eq!(text, DOCUMENT_TEXT);
    }
}
