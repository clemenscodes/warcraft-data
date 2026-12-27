use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct AbilityLevelError {
    level: usize,
    maximum_level: usize,
}

impl Layer for AbilityLevelError {
    type Layer = DomainLayer;
}

impl ValueObject for AbilityLevelError {}

impl From<(usize, usize)> for AbilityLevelError {
    fn from((level, maximum_level): (usize, usize)) -> Self {
        Self {
            level,
            maximum_level,
        }
    }
}

impl fmt::Display for AbilityLevelError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            level,
            maximum_level,
        } = self;
        write!(
            formatter,
            "the ability has the levels 1 to {maximum_level} and no level {level}"
        )
    }
}

impl core::error::Error for AbilityLevelError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_error_names_the_level_and_the_maximum_level() {
        let error = AbilityLevelError::from((4, 3));

        let text = error.to_string();

        assert_eq!(text, "the ability has the levels 1 to 3 and no level 4");
    }
}
