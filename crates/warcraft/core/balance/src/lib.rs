#![no_std]

mod blueprint;
mod bonus;
mod effectiveness;
mod matrix;

pub use blueprint::GameplayConstantsBlueprint;
pub use bonus::{AgilityBonuses, IntelligenceBonuses, StrengthBonuses};
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use effectiveness::DamageEffectiveness;
pub use matrix::{DamageMatrix, DamageMatrixBlueprint};
use warcraft_core_quantity::Multiplier;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct GameplayConstants {
    blueprint: GameplayConstantsBlueprint,
}

impl Layer for GameplayConstants {
    type Layer = DomainLayer;
}

impl ValueObject for GameplayConstants {}

impl From<GameplayConstantsBlueprint> for GameplayConstants {
    fn from(blueprint: GameplayConstantsBlueprint) -> Self {
        Self { blueprint }
    }
}

impl GameplayConstants {
    pub fn strength_bonuses(&self) -> StrengthBonuses {
        self.blueprint.strength_bonuses
    }

    pub fn intelligence_bonuses(&self) -> IntelligenceBonuses {
        self.blueprint.intelligence_bonuses
    }

    pub fn agility_bonuses(&self) -> AgilityBonuses {
        self.blueprint.agility_bonuses
    }

    pub fn maximum_hero_level(&self) -> u32 {
        self.blueprint.maximum_hero_level
    }

    pub fn damage_matrix(&self) -> DamageMatrix {
        self.blueprint.damage_matrix
    }
}

impl Default for GameplayConstants {
    fn default() -> Self {
        let normal_attack = [1000, 1500, 1000, 700, 1000, 1000, 50, 1000].map(Multiplier::from);
        let pierce_attack = [2000, 750, 1000, 350, 1000, 500, 50, 1500].map(Multiplier::from);
        let siege_attack = [1000, 500, 1000, 1500, 1000, 500, 50, 1500].map(Multiplier::from);
        let magic_attack = [1250, 750, 2000, 350, 1000, 500, 50, 1000].map(Multiplier::from);
        let chaos_attack = [1000, 1000, 1000, 1000, 1000, 1000, 1000, 1000].map(Multiplier::from);
        let spell_attack = [1000, 1000, 1000, 1000, 1000, 700, 50, 1000].map(Multiplier::from);
        let hero_attack = [1000, 1000, 1000, 500, 1000, 1000, 50, 1000].map(Multiplier::from);
        let damage_matrix = DamageMatrix::from(DamageMatrixBlueprint {
            normal_attack: DamageEffectiveness::from(normal_attack),
            pierce_attack: DamageEffectiveness::from(pierce_attack),
            siege_attack: DamageEffectiveness::from(siege_attack),
            magic_attack: DamageEffectiveness::from(magic_attack),
            chaos_attack: DamageEffectiveness::from(chaos_attack),
            spell_attack: DamageEffectiveness::from(spell_attack),
            hero_attack: DamageEffectiveness::from(hero_attack),
        });
        let attack_bonus = Multiplier::from(1000);
        let regeneration_bonus = Multiplier::from(50);
        let defense_bonus = Multiplier::from(300);
        let attack_speed_bonus = Multiplier::from(20);
        let blueprint = GameplayConstantsBlueprint {
            strength_bonuses: StrengthBonuses::from((attack_bonus, 25, regeneration_bonus)),
            intelligence_bonuses: IntelligenceBonuses::from((15, regeneration_bonus)),
            agility_bonuses: AgilityBonuses::from((defense_bonus, attack_speed_bonus)),
            maximum_hero_level: 10,
            damage_matrix,
        };
        Self { blueprint }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use warcraft_core_combat::AttackType;

    #[test]
    fn the_default_constants_are_the_ones_of_the_game() {
        let gameplay_constants = GameplayConstants::default();

        let strength_bonuses = gameplay_constants.strength_bonuses();

        let intelligence_bonuses = gameplay_constants.intelligence_bonuses();
        let agility_bonuses = gameplay_constants.agility_bonuses();
        assert_eq!(gameplay_constants.maximum_hero_level(), 10);
        assert_eq!(strength_bonuses.hit_point_bonus(), 25);
        assert_eq!(intelligence_bonuses.mana_bonus(), 15);
        assert_eq!(agility_bonuses.defense_bonus(), Multiplier::from(300));
    }

    #[test]
    fn chaos_deals_its_full_damage_to_every_armor() {
        let damage_matrix = GameplayConstants::default().damage_matrix();

        let effectiveness = damage_matrix.resolve_effectiveness(AttackType::ChaosAttack);

        assert_eq!(effectiveness.multipliers(), [Multiplier::from(1000); 8]);
    }

    #[test]
    fn the_constants_of_a_blueprint_contain_its_values() {
        let blueprint = GameplayConstantsBlueprint {
            maximum_hero_level: 20,
            ..GameplayConstantsBlueprint::default()
        };

        let gameplay_constants = GameplayConstants::from(blueprint);

        assert_eq!(gameplay_constants.maximum_hero_level(), 20);
        assert_eq!(gameplay_constants.damage_matrix(), DamageMatrix::default());
    }
}
