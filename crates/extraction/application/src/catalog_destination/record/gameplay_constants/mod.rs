pub mod bonuses;
pub mod damage_matrix;

use bonuses::agility::AgilityBonuses;
use bonuses::intelligence::IntelligenceBonuses;
use bonuses::strength::StrengthBonuses;
use damage_matrix::DamageMatrix;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::gameplay_constants;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct GameplayConstants {
    pub strength_bonuses: StrengthBonuses,
    pub intelligence_bonuses: IntelligenceBonuses,
    pub agility_bonuses: AgilityBonuses,
    pub maximum_hero_level: u32,
    pub damage_matrix: DamageMatrix,
}

impl Layer for GameplayConstants {
    type Layer = ApplicationLayer;
}

impl From<gameplay_constants::GameplayConstants> for GameplayConstants {
    fn from(record: gameplay_constants::GameplayConstants) -> Self {
        let gameplay_constants::GameplayConstants {
            strength_bonuses,
            intelligence_bonuses,
            agility_bonuses,
            maximum_hero_level,
            damage_matrix,
        } = record;
        Self {
            strength_bonuses: StrengthBonuses::from(strength_bonuses),
            intelligence_bonuses: IntelligenceBonuses::from(intelligence_bonuses),
            agility_bonuses: AgilityBonuses::from(agility_bonuses),
            maximum_hero_level,
            damage_matrix: DamageMatrix::from(damage_matrix),
        }
    }
}
