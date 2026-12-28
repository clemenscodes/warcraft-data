use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::objects::object::definition::ability;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum AbilityClass {
    #[default]
    Standard,
    Ultimate,
}

impl Layer for AbilityClass {
    type Layer = ApplicationLayer;
}

impl From<ability::AbilityClass> for AbilityClass {
    fn from(ability_class: ability::AbilityClass) -> Self {
        match ability_class {
            ability::AbilityClass::Standard => Self::Standard,
            ability::AbilityClass::Ultimate => Self::Ultimate,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_ability_class_of_the_core_has_its_counterpart() {
        let ability_classes = [
            ability::AbilityClass::Standard,
            ability::AbilityClass::Ultimate,
        ];

        let counterparts = ability_classes.map(AbilityClass::from);

        assert_eq!(
            counterparts,
            [AbilityClass::Standard, AbilityClass::Ultimate,]
        );
    }
}
