use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::objects::object::definition::unit::combat;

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

impl From<combat::DefenseType> for DefenseType {
    fn from(defense_type: combat::DefenseType) -> Self {
        match defense_type {
            combat::DefenseType::LightArmor => Self::LightArmor,
            combat::DefenseType::MediumArmor => Self::MediumArmor,
            combat::DefenseType::HeavyArmor => Self::HeavyArmor,
            combat::DefenseType::Fortification => Self::Fortification,
            combat::DefenseType::NormalArmor => Self::NormalArmor,
            combat::DefenseType::HeroArmor => Self::HeroArmor,
            combat::DefenseType::DivineArmor => Self::DivineArmor,
            combat::DefenseType::Absence => Self::Absence,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_defense_type_of_the_core_has_its_counterpart() {
        let defense_types = [
            combat::DefenseType::LightArmor,
            combat::DefenseType::MediumArmor,
            combat::DefenseType::HeavyArmor,
            combat::DefenseType::Fortification,
            combat::DefenseType::NormalArmor,
            combat::DefenseType::HeroArmor,
            combat::DefenseType::DivineArmor,
            combat::DefenseType::Absence,
        ];

        let counterparts = defense_types.map(DefenseType::from);

        assert_eq!(
            counterparts,
            [
                DefenseType::LightArmor,
                DefenseType::MediumArmor,
                DefenseType::HeavyArmor,
                DefenseType::Fortification,
                DefenseType::NormalArmor,
                DefenseType::HeroArmor,
                DefenseType::DivineArmor,
                DefenseType::Absence,
            ]
        );
    }
}
