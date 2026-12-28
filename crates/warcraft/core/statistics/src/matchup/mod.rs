mod strength;

use domain_driven_design_application::layer::{DomainLayer, Layer};
pub use strength::MatchupStrength;
use warcraft_core_balance::DamageMatrix;
use warcraft_core_combat::{AttackType, DefenseType};

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct Matchup {
    damage_factor: f32,
    strength: MatchupStrength,
}

impl Layer for Matchup {
    type Layer = DomainLayer;
}

impl Matchup {
    pub fn damage_factor(&self) -> f32 {
        self.damage_factor
    }

    pub fn strength(&self) -> MatchupStrength {
        self.strength
    }
}

impl From<(AttackType, DefenseType, DamageMatrix)> for Matchup {
    fn from(
        (attack_type, defense_type, damage_matrix): (AttackType, DefenseType, DamageMatrix),
    ) -> Self {
        let effectiveness = damage_matrix.resolve_effectiveness(attack_type);
        let damage_factor = f32::from(effectiveness.resolve_multiplier(defense_type));
        let strength = MatchupStrength::from(damage_factor);
        Self {
            damage_factor,
            strength,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use warcraft_core_balance::GameplayConstants;

    #[test]
    fn the_damage_matrix_decides_a_matchup() {
        let damage_matrix = GameplayConstants::default().damage_matrix();

        let matchup = Matchup::from((
            AttackType::PierceAttack,
            DefenseType::LightArmor,
            damage_matrix,
        ));

        assert_eq!(matchup.damage_factor(), 2.0);
        assert_eq!(matchup.strength(), MatchupStrength::Strength);
    }
}
