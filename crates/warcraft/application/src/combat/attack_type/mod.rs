use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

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

impl From<AttackType> for warcraft_core_combat::AttackType {
    fn from(attack_type: AttackType) -> Self {
        match attack_type {
            AttackType::NormalAttack => Self::NormalAttack,
            AttackType::PierceAttack => Self::PierceAttack,
            AttackType::SiegeAttack => Self::SiegeAttack,
            AttackType::MagicAttack => Self::MagicAttack,
            AttackType::ChaosAttack => Self::ChaosAttack,
            AttackType::HeroAttack => Self::HeroAttack,
            AttackType::SpellAttack => Self::SpellAttack,
            AttackType::UnknownType => Self::UnknownType,
        }
    }
}

impl From<warcraft_core_combat::AttackType> for AttackType {
    fn from(attack_type: warcraft_core_combat::AttackType) -> Self {
        match attack_type {
            warcraft_core_combat::AttackType::NormalAttack => Self::NormalAttack,
            warcraft_core_combat::AttackType::PierceAttack => Self::PierceAttack,
            warcraft_core_combat::AttackType::SiegeAttack => Self::SiegeAttack,
            warcraft_core_combat::AttackType::MagicAttack => Self::MagicAttack,
            warcraft_core_combat::AttackType::ChaosAttack => Self::ChaosAttack,
            warcraft_core_combat::AttackType::HeroAttack => Self::HeroAttack,
            warcraft_core_combat::AttackType::SpellAttack => Self::SpellAttack,
            warcraft_core_combat::AttackType::UnknownType => Self::UnknownType,
        }
    }
}

impl fmt::Display for AttackType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let attack_type = warcraft_core_combat::AttackType::from(*self);
        fmt::Display::fmt(&attack_type, formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_attack_type_is_translated_into_its_counterpart_of_the_core() {
        let attack_types = [
            AttackType::NormalAttack,
            AttackType::PierceAttack,
            AttackType::SiegeAttack,
            AttackType::MagicAttack,
            AttackType::ChaosAttack,
            AttackType::HeroAttack,
            AttackType::SpellAttack,
            AttackType::UnknownType,
        ];

        let counterparts = attack_types.map(warcraft_core_combat::AttackType::from);

        let expectation = [
            warcraft_core_combat::AttackType::NormalAttack,
            warcraft_core_combat::AttackType::PierceAttack,
            warcraft_core_combat::AttackType::SiegeAttack,
            warcraft_core_combat::AttackType::MagicAttack,
            warcraft_core_combat::AttackType::ChaosAttack,
            warcraft_core_combat::AttackType::HeroAttack,
            warcraft_core_combat::AttackType::SpellAttack,
            warcraft_core_combat::AttackType::UnknownType,
        ];
        assert_eq!(counterparts, expectation);
        assert_eq!(counterparts.map(AttackType::from), attack_types);
    }

    #[test]
    fn an_attack_type_reads_as_its_label() {
        let attack_types = [AttackType::PierceAttack, AttackType::UnknownType];

        let labels = attack_types.map(|attack_type| attack_type.to_string());

        assert_eq!(labels, ["Piercing", "Unknown"]);
    }
}
