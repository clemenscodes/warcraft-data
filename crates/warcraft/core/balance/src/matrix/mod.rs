mod blueprint;

use crate::effectiveness::DamageEffectiveness;
pub use blueprint::DamageMatrixBlueprint;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_combat::AttackType;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct DamageMatrix {
    blueprint: DamageMatrixBlueprint,
}

impl Layer for DamageMatrix {
    type Layer = DomainLayer;
}

impl ValueObject for DamageMatrix {}

impl From<DamageMatrixBlueprint> for DamageMatrix {
    fn from(blueprint: DamageMatrixBlueprint) -> Self {
        Self { blueprint }
    }
}

impl DamageMatrix {
    pub fn normal_attack(&self) -> DamageEffectiveness {
        self.blueprint.normal_attack
    }

    pub fn pierce_attack(&self) -> DamageEffectiveness {
        self.blueprint.pierce_attack
    }

    pub fn siege_attack(&self) -> DamageEffectiveness {
        self.blueprint.siege_attack
    }

    pub fn magic_attack(&self) -> DamageEffectiveness {
        self.blueprint.magic_attack
    }

    pub fn chaos_attack(&self) -> DamageEffectiveness {
        self.blueprint.chaos_attack
    }

    pub fn spell_attack(&self) -> DamageEffectiveness {
        self.blueprint.spell_attack
    }

    pub fn hero_attack(&self) -> DamageEffectiveness {
        self.blueprint.hero_attack
    }

    pub fn resolve_effectiveness(&self, attack_type: AttackType) -> DamageEffectiveness {
        match attack_type {
            AttackType::NormalAttack => self.blueprint.normal_attack,
            AttackType::PierceAttack => self.blueprint.pierce_attack,
            AttackType::SiegeAttack => self.blueprint.siege_attack,
            AttackType::MagicAttack => self.blueprint.magic_attack,
            AttackType::ChaosAttack => self.blueprint.chaos_attack,
            AttackType::SpellAttack => self.blueprint.spell_attack,
            AttackType::HeroAttack => self.blueprint.hero_attack,
            AttackType::UnknownType => DamageEffectiveness::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use warcraft_core_quantity::Multiplier;

    #[test]
    fn every_attack_type_has_the_effectiveness_of_its_name() {
        let [
            normal_attack,
            pierce_attack,
            siege_attack,
            magic_attack,
            chaos_attack,
            spell_attack,
            hero_attack,
        ] = [1, 2, 3, 4, 5, 6, 7].map(|thousandth_count| {
            let multiplier = Multiplier::from(thousandth_count);
            DamageEffectiveness::from([multiplier; 8])
        });
        let damage_matrix = DamageMatrix::from(DamageMatrixBlueprint {
            normal_attack,
            pierce_attack,
            siege_attack,
            magic_attack,
            chaos_attack,
            spell_attack,
            hero_attack,
        });

        let effectivenesses = [
            AttackType::NormalAttack,
            AttackType::PierceAttack,
            AttackType::SiegeAttack,
            AttackType::MagicAttack,
            AttackType::ChaosAttack,
            AttackType::SpellAttack,
            AttackType::HeroAttack,
            AttackType::UnknownType,
        ]
        .map(|attack_type| damage_matrix.resolve_effectiveness(attack_type));

        let expectation = [
            damage_matrix.normal_attack(),
            damage_matrix.pierce_attack(),
            damage_matrix.siege_attack(),
            damage_matrix.magic_attack(),
            damage_matrix.chaos_attack(),
            damage_matrix.spell_attack(),
            damage_matrix.hero_attack(),
            DamageEffectiveness::default(),
        ];
        assert_eq!(effectivenesses, expectation);
        assert_eq!(damage_matrix.spell_attack(), spell_attack);
        assert_eq!(damage_matrix.hero_attack(), hero_attack);
    }
}
