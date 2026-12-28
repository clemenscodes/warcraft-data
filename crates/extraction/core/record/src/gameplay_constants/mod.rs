pub mod bonuses;
pub mod damage_matrix;

use crate::quantity::Multiplier;
use bonuses::{AgilityBonuses, IntelligenceBonuses, StrengthBonuses};
use damage_matrix::{DamageEffectiveness, DamageMatrix};
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct GameplayConstants {
    pub strength_bonuses: StrengthBonuses,
    pub intelligence_bonuses: IntelligenceBonuses,
    pub agility_bonuses: AgilityBonuses,
    pub maximum_hero_level: u32,
    pub damage_matrix: DamageMatrix,
}

impl Layer for GameplayConstants {
    type Layer = DomainLayer;
}

impl ValueObject for GameplayConstants {}

impl Default for GameplayConstants {
    fn default() -> Self {
        let normal_attack = [1000, 1500, 1000, 700, 1000, 1000, 50, 1000].map(Multiplier::from);
        let pierce_attack = [2000, 750, 1000, 350, 1000, 500, 50, 1500].map(Multiplier::from);
        let siege_attack = [1000, 500, 1000, 1500, 1000, 500, 50, 1500].map(Multiplier::from);
        let magic_attack = [1250, 750, 2000, 350, 1000, 500, 50, 1000].map(Multiplier::from);
        let chaos_attack = [1000, 1000, 1000, 1000, 1000, 1000, 1000, 1000].map(Multiplier::from);
        let spell_attack = [1000, 1000, 1000, 1000, 1000, 700, 50, 1000].map(Multiplier::from);
        let hero_attack = [1000, 1000, 1000, 500, 1000, 1000, 50, 1000].map(Multiplier::from);
        let regeneration_bonus = Multiplier::from(50);
        Self {
            strength_bonuses: StrengthBonuses {
                attack_bonus: Multiplier::from(1000),
                hit_point_bonus: 25,
                regeneration_bonus,
            },
            intelligence_bonuses: IntelligenceBonuses {
                mana_bonus: 15,
                regeneration_bonus,
            },
            agility_bonuses: AgilityBonuses {
                defense_bonus: Multiplier::from(300),
                attack_speed_bonus: Multiplier::from(20),
            },
            maximum_hero_level: 10,
            damage_matrix: DamageMatrix {
                normal_attack: DamageEffectiveness {
                    multipliers: normal_attack,
                },
                pierce_attack: DamageEffectiveness {
                    multipliers: pierce_attack,
                },
                siege_attack: DamageEffectiveness {
                    multipliers: siege_attack,
                },
                magic_attack: DamageEffectiveness {
                    multipliers: magic_attack,
                },
                chaos_attack: DamageEffectiveness {
                    multipliers: chaos_attack,
                },
                spell_attack: DamageEffectiveness {
                    multipliers: spell_attack,
                },
                hero_attack: DamageEffectiveness {
                    multipliers: hero_attack,
                },
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_constants_are_the_ones_of_the_game() {
        let gameplay_constants = GameplayConstants::default();

        let GameplayConstants {
            strength_bonuses,
            intelligence_bonuses,
            agility_bonuses,
            maximum_hero_level,
            damage_matrix,
        } = gameplay_constants;

        assert_eq!(maximum_hero_level, 10);
        assert_eq!(strength_bonuses.hit_point_bonus, 25);
        assert_eq!(intelligence_bonuses.mana_bonus, 15);
        assert_eq!(agility_bonuses.defense_bonus, Multiplier::from(300));
        let multipliers = damage_matrix.chaos_attack.multipliers;
        assert_eq!(multipliers, [Multiplier::from(1000); 8]);
    }
}
