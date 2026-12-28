use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum DefenseType {
    LightArmor,
    MediumArmor,
    HeavyArmor,
    Fortification,
    NormalArmor,
    HeroArmor,
    DivineArmor,
    #[default]
    Absence,
}

impl Layer for DefenseType {
    type Layer = ApplicationLayer;
}

impl From<DefenseType> for warcraft_core_combat::DefenseType {
    fn from(defense_type: DefenseType) -> Self {
        match defense_type {
            DefenseType::LightArmor => Self::LightArmor,
            DefenseType::MediumArmor => Self::MediumArmor,
            DefenseType::HeavyArmor => Self::HeavyArmor,
            DefenseType::Fortification => Self::Fortification,
            DefenseType::NormalArmor => Self::NormalArmor,
            DefenseType::HeroArmor => Self::HeroArmor,
            DefenseType::DivineArmor => Self::DivineArmor,
            DefenseType::Absence => Self::Absence,
        }
    }
}

impl From<warcraft_core_combat::DefenseType> for DefenseType {
    fn from(defense_type: warcraft_core_combat::DefenseType) -> Self {
        match defense_type {
            warcraft_core_combat::DefenseType::LightArmor => Self::LightArmor,
            warcraft_core_combat::DefenseType::MediumArmor => Self::MediumArmor,
            warcraft_core_combat::DefenseType::HeavyArmor => Self::HeavyArmor,
            warcraft_core_combat::DefenseType::Fortification => Self::Fortification,
            warcraft_core_combat::DefenseType::NormalArmor => Self::NormalArmor,
            warcraft_core_combat::DefenseType::HeroArmor => Self::HeroArmor,
            warcraft_core_combat::DefenseType::DivineArmor => Self::DivineArmor,
            warcraft_core_combat::DefenseType::Absence => Self::Absence,
        }
    }
}

impl fmt::Display for DefenseType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let defense_type = warcraft_core_combat::DefenseType::from(*self);
        fmt::Display::fmt(&defense_type, formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_defense_type_is_translated_into_its_counterpart_of_the_core() {
        let defense_types = [
            DefenseType::LightArmor,
            DefenseType::MediumArmor,
            DefenseType::HeavyArmor,
            DefenseType::Fortification,
            DefenseType::NormalArmor,
            DefenseType::HeroArmor,
            DefenseType::DivineArmor,
            DefenseType::Absence,
        ];

        let counterparts = defense_types.map(warcraft_core_combat::DefenseType::from);

        let expectation = [
            warcraft_core_combat::DefenseType::LightArmor,
            warcraft_core_combat::DefenseType::MediumArmor,
            warcraft_core_combat::DefenseType::HeavyArmor,
            warcraft_core_combat::DefenseType::Fortification,
            warcraft_core_combat::DefenseType::NormalArmor,
            warcraft_core_combat::DefenseType::HeroArmor,
            warcraft_core_combat::DefenseType::DivineArmor,
            warcraft_core_combat::DefenseType::Absence,
        ];
        assert_eq!(counterparts, expectation);
        assert_eq!(counterparts.map(DefenseType::from), defense_types);
    }

    #[test]
    fn a_defense_type_reads_as_its_label() {
        let defense_types = [DefenseType::LightArmor, DefenseType::Absence];

        let labels = defense_types.map(|defense_type| defense_type.to_string());

        assert_eq!(labels, ["Light", "Unarmored"]);
    }
}
