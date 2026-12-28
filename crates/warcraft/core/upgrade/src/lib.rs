#![no_std]

mod unit_swap;

use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use unit_swap::UnitSwap;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct UpgradeDefinition {
    maximum_level: usize,
}

impl Layer for UpgradeDefinition {
    type Layer = DomainLayer;
}

impl ValueObject for UpgradeDefinition {}

impl UpgradeDefinition {
    pub fn maximum_level(&self) -> usize {
        self.maximum_level
    }
}

impl From<usize> for UpgradeDefinition {
    fn from(maximum_level: usize) -> Self {
        Self { maximum_level }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_upgrade_contains_its_maximum_level() {
        let maximum_level = 3;

        let upgrade = UpgradeDefinition::from(maximum_level);

        assert_eq!(upgrade.maximum_level(), 3);
    }
}
