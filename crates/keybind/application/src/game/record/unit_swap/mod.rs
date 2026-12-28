use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use keybind_core_upgrade::UnitSwap;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct UnitSwapRecord {
    pub former_unit: ObjectIdentity,
    pub replacement_unit: ObjectIdentity,
}

impl Layer for UnitSwapRecord {
    type Layer = ApplicationLayer;
}

impl From<UnitSwapRecord> for UnitSwap {
    fn from(unit_swap_record: UnitSwapRecord) -> Self {
        let UnitSwapRecord {
            former_unit,
            replacement_unit,
        } = unit_swap_record;
        let former_unit = keybind_core_identity::ObjectIdentity::from(former_unit);
        let replacement_unit = keybind_core_identity::ObjectIdentity::from(replacement_unit);
        Self::from((former_unit, replacement_unit))
    }
}
