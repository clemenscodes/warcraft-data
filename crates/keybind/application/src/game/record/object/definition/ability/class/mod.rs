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

impl From<AbilityClass> for keybind_core_ability::AbilityClass {
    fn from(kind: AbilityClass) -> Self {
        match kind {
            AbilityClass::Standard => Self::Standard,
            AbilityClass::Ultimate => Self::Ultimate,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_is_the_kind_of_the_core() {
        let kinds = [AbilityClass::Standard, AbilityClass::Ultimate];

        let core_kinds = kinds.map(keybind_core_ability::AbilityClass::from);

        assert_eq!(
            core_kinds,
            [
                keybind_core_ability::AbilityClass::Standard,
                keybind_core_ability::AbilityClass::Ultimate
            ]
        );
    }
}
