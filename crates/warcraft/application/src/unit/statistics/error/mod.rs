use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use std::fmt;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct UnitStatisticsError {
    identity: ObjectIdentity,
}

impl Layer for UnitStatisticsError {
    type Layer = ApplicationLayer;
}

impl From<ObjectIdentity> for UnitStatisticsError {
    fn from(identity: ObjectIdentity) -> Self {
        Self { identity }
    }
}

impl fmt::Display for UnitStatisticsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "the catalog has no unit `{}`", self.identity)
    }
}

impl core::error::Error for UnitStatisticsError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_unit_is_an_error_that_names_its_identity() {
        let error = UnitStatisticsError::from(ObjectIdentity::new("none"));

        let text = error.to_string();

        assert_eq!(text, "the catalog has no unit `none`");
    }
}
