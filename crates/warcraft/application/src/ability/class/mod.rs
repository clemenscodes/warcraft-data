use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum AbilityClass {
    #[default]
    Standard,
    Ultimate,
}

impl Layer for AbilityClass {
    type Layer = ApplicationLayer;
}

impl From<AbilityClass> for warcraft_core_ability::AbilityClass {
    fn from(ability_class: AbilityClass) -> Self {
        match ability_class {
            AbilityClass::Standard => Self::Standard,
            AbilityClass::Ultimate => Self::Ultimate,
        }
    }
}

impl From<warcraft_core_ability::AbilityClass> for AbilityClass {
    fn from(ability_class: warcraft_core_ability::AbilityClass) -> Self {
        match ability_class {
            warcraft_core_ability::AbilityClass::Standard => Self::Standard,
            warcraft_core_ability::AbilityClass::Ultimate => Self::Ultimate,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ability_class_is_translated_into_its_counterpart_of_the_core() {
        let ability_classes = [AbilityClass::Standard, AbilityClass::Ultimate];

        let counterparts = ability_classes.map(warcraft_core_ability::AbilityClass::from);

        let expectation = [
            warcraft_core_ability::AbilityClass::Standard,
            warcraft_core_ability::AbilityClass::Ultimate,
        ];
        assert_eq!(counterparts, expectation);
        assert_eq!(counterparts.map(AbilityClass::from), ability_classes);
    }
}
