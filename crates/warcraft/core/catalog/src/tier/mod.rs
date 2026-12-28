use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct UnitTiers {
    units: Vec<ObjectIdentity>,
}

impl Layer for UnitTiers {
    type Layer = DomainLayer;
}

impl ValueObject for UnitTiers {}

impl From<Vec<ObjectIdentity>> for UnitTiers {
    fn from(units: Vec<ObjectIdentity>) -> Self {
        Self { units }
    }
}

impl UnitTiers {
    pub fn units(&self) -> &[ObjectIdentity] {
        &self.units
    }

    pub fn maybe_strongest_unit(&self) -> Option<ObjectIdentity> {
        self.units.last().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tiers_of_a_unit_remain_in_their_order_with_the_strongest_last() {
        let units = ["osw1", "osw2", "osw3"].map(ObjectIdentity::new);

        let unit_tiers = UnitTiers::from(units.to_vec());

        assert_eq!(unit_tiers.units(), units);
        assert_eq!(unit_tiers.maybe_strongest_unit(), Some(units[2]));
    }
}
