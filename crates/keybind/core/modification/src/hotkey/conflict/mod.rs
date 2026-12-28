use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_command_card::SlotName;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct HotkeyConflict {
    slot_name: SlotName,
}

impl Layer for HotkeyConflict {
    type Layer = DomainLayer;
}

impl ValueObject for HotkeyConflict {}

impl HotkeyConflict {
    pub fn slot_name(&self) -> &SlotName {
        &self.slot_name
    }
}

impl From<SlotName> for HotkeyConflict {
    fn from(slot_name: SlotName) -> Self {
        Self { slot_name }
    }
}
