use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct UnitSwap {
    former_unit: ObjectIdentity,
    replacement_unit: ObjectIdentity,
}

impl Layer for UnitSwap {
    type Layer = DomainLayer;
}

impl ValueObject for UnitSwap {}

impl UnitSwap {
    pub fn former_unit(&self) -> ObjectIdentity {
        self.former_unit
    }

    pub fn replacement_unit(&self) -> ObjectIdentity {
        self.replacement_unit
    }
}

impl From<(ObjectIdentity, ObjectIdentity)> for UnitSwap {
    fn from((former_unit, replacement_unit): (ObjectIdentity, ObjectIdentity)) -> Self {
        Self {
            former_unit,
            replacement_unit,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_swap_contains_the_former_unit_and_its_replacement() {
        let former_unit = ObjectIdentity::new("ohun");
        let replacement_unit = ObjectIdentity::new("otbk");

        let unit_swap = UnitSwap::from((former_unit, replacement_unit));

        assert_eq!(unit_swap.former_unit(), former_unit);
        assert_eq!(unit_swap.replacement_unit().text(), "otbk");
    }
}
