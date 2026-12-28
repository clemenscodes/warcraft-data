use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::objects::object::definition::unit::combat::attack;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum AttackType {
    NormalAttack,
    PierceAttack,
    SiegeAttack,
    MagicAttack,
    ChaosAttack,
    HeroAttack,
    SpellAttack,
    #[default]
    UnknownType,
}

impl Layer for AttackType {
    type Layer = ApplicationLayer;
}

impl From<attack::AttackType> for AttackType {
    fn from(attack_type: attack::AttackType) -> Self {
        match attack_type {
            attack::AttackType::NormalAttack => Self::NormalAttack,
            attack::AttackType::PierceAttack => Self::PierceAttack,
            attack::AttackType::SiegeAttack => Self::SiegeAttack,
            attack::AttackType::MagicAttack => Self::MagicAttack,
            attack::AttackType::ChaosAttack => Self::ChaosAttack,
            attack::AttackType::HeroAttack => Self::HeroAttack,
            attack::AttackType::SpellAttack => Self::SpellAttack,
            attack::AttackType::UnknownType => Self::UnknownType,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_attack_type_of_the_core_has_its_counterpart() {
        let attack_types = [
            attack::AttackType::NormalAttack,
            attack::AttackType::PierceAttack,
            attack::AttackType::SiegeAttack,
            attack::AttackType::MagicAttack,
            attack::AttackType::ChaosAttack,
            attack::AttackType::HeroAttack,
            attack::AttackType::SpellAttack,
            attack::AttackType::UnknownType,
        ];

        let counterparts = attack_types.map(AttackType::from);

        assert_eq!(
            counterparts,
            [
                AttackType::NormalAttack,
                AttackType::PierceAttack,
                AttackType::SiegeAttack,
                AttackType::MagicAttack,
                AttackType::ChaosAttack,
                AttackType::HeroAttack,
                AttackType::SpellAttack,
                AttackType::UnknownType,
            ]
        );
    }
}
