use domain_driven_design_application::anti_corruption_layer::AntiCorruptionLayer;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use extraction_application::catalog_destination::record::gameplay_constants;
use extraction_application::catalog_destination::record::gameplay_constants::bonuses::{
    agility, intelligence, strength,
};
use extraction_application::catalog_destination::record::gameplay_constants::damage_matrix;
use warcraft_application::catalog::record::gameplay_constants::GameplayConstantsRecord;
use warcraft_application::catalog::record::gameplay_constants::bonus::agility::AgilityBonusesRecord;
use warcraft_application::catalog::record::gameplay_constants::bonus::intelligence::IntelligenceBonusesRecord;
use warcraft_application::catalog::record::gameplay_constants::bonus::strength::StrengthBonusesRecord;
use warcraft_application::catalog::record::gameplay_constants::damage_matrix::DamageMatrixRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct GameplayConstantsTranslation {
    gameplay_constants: gameplay_constants::GameplayConstants,
}

impl Layer for GameplayConstantsTranslation {
    type Layer = InfrastructureLayer;
}

impl AntiCorruptionLayer for GameplayConstantsTranslation {}

impl From<gameplay_constants::GameplayConstants> for GameplayConstantsTranslation {
    fn from(gameplay_constants: gameplay_constants::GameplayConstants) -> Self {
        Self { gameplay_constants }
    }
}

impl GameplayConstantsTranslation {
    fn translate_strength(bonuses: strength::StrengthBonuses) -> StrengthBonusesRecord {
        let strength::StrengthBonuses {
            attack_bonus,
            hit_point_bonus,
            regeneration_bonus,
        } = bonuses;
        StrengthBonusesRecord {
            attack_bonus,
            hit_point_bonus,
            regeneration_bonus,
        }
    }

    fn translate_intelligence(
        bonuses: intelligence::IntelligenceBonuses,
    ) -> IntelligenceBonusesRecord {
        let intelligence::IntelligenceBonuses {
            mana_bonus,
            regeneration_bonus,
        } = bonuses;
        IntelligenceBonusesRecord {
            mana_bonus,
            regeneration_bonus,
        }
    }

    fn translate_agility(bonuses: agility::AgilityBonuses) -> AgilityBonusesRecord {
        let agility::AgilityBonuses {
            defense_bonus,
            attack_speed_bonus,
        } = bonuses;
        AgilityBonusesRecord {
            defense_bonus,
            attack_speed_bonus,
        }
    }

    fn translate_matrix(matrix: damage_matrix::DamageMatrix) -> DamageMatrixRecord {
        let damage_matrix::DamageMatrix {
            normal_attack,
            pierce_attack,
            siege_attack,
            magic_attack,
            chaos_attack,
            spell_attack,
            hero_attack,
        } = matrix;
        DamageMatrixRecord {
            normal_attack,
            pierce_attack,
            siege_attack,
            magic_attack,
            chaos_attack,
            spell_attack,
            hero_attack,
        }
    }
}

impl From<GameplayConstantsTranslation> for GameplayConstantsRecord {
    fn from(translation: GameplayConstantsTranslation) -> Self {
        let gameplay_constants::GameplayConstants {
            strength_bonuses,
            intelligence_bonuses,
            agility_bonuses,
            maximum_hero_level,
            damage_matrix,
        } = translation.gameplay_constants;
        Self {
            strength_bonuses: GameplayConstantsTranslation::translate_strength(strength_bonuses),
            intelligence_bonuses: GameplayConstantsTranslation::translate_intelligence(
                intelligence_bonuses,
            ),
            agility_bonuses: GameplayConstantsTranslation::translate_agility(agility_bonuses),
            maximum_hero_level,
            damage_matrix: GameplayConstantsTranslation::translate_matrix(damage_matrix),
        }
    }
}
