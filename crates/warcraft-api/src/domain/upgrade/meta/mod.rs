//! [`UpgradeMeta`]: how many research tiers an upgrade has.

use stack_domain_driven_design_core::layer::DomainLayer;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::value_object::ValueObject;

/// Upgrade metadata: how many research tiers the upgrade has.
#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct UpgradeMeta {
    max_level: usize,
}

impl UpgradeMeta {
    pub fn new(max_level: usize) -> Self {
        Self { max_level }
    }

    pub fn max_level(&self) -> usize {
        self.max_level
    }
}

// DDD role: immutable, equality-by-value → Value Object.
impl Layer for UpgradeMeta {
    type Layer = DomainLayer;
}
impl ValueObject for UpgradeMeta {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upgrade_meta_stores_max_level() {
        let meta = UpgradeMeta::new(3);
        assert_eq!(meta.max_level(), 3);
    }
}
