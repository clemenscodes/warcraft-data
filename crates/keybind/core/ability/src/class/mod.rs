use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum AbilityClass {
    #[default]
    Standard,
    Ultimate,
}

impl Layer for AbilityClass {
    type Layer = DomainLayer;
}

impl ValueObject for AbilityClass {}

impl From<bool> for AbilityClass {
    fn from(ultimate: bool) -> Self {
        match ultimate {
            true => Self::Ultimate,
            false => Self::Standard,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flag_makes_the_class_of_an_ability() {
        let classes = [true, false].map(AbilityClass::from);

        assert_eq!(classes, [AbilityClass::Ultimate, AbilityClass::default()]);
    }
}
