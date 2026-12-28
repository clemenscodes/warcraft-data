use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_upgrade::UnitSwap;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitSwapRecord<'text> {
    pub former_unit: &'text str,
    pub replacement_unit: &'text str,
}

impl Layer for UnitSwapRecord<'_> {
    type Layer = ApplicationLayer;
}

impl From<UnitSwapRecord<'static>> for UnitSwap {
    fn from(record: UnitSwapRecord<'static>) -> Self {
        let UnitSwapRecord {
            former_unit,
            replacement_unit,
        } = record;
        let former_unit = ObjectIdentity::from(former_unit);
        let replacement_unit = ObjectIdentity::from(replacement_unit);
        Self::from((former_unit, replacement_unit))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_record_of_a_unit_swap_converts_into_its_counterpart_of_the_core() {
        let record = UnitSwapRecord {
            former_unit: "hmtt",
            replacement_unit: "hrtt",
        };

        let counterpart = UnitSwap::from(record);

        let expectation = UnitSwap::from((
            ObjectIdentity::from("hmtt"),
            ObjectIdentity::from("hrtt"),
        ));
        assert_eq!(counterpart, expectation);
    }
}
