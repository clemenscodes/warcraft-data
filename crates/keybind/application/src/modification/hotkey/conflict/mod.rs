use crate::command_card::SlotName;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct HotkeyConflict {
    slot_name: SlotName,
}

impl Layer for HotkeyConflict {
    type Layer = ApplicationLayer;
}

impl ReadModel for HotkeyConflict {}

impl From<&keybind_core_modification::hotkey::HotkeyConflict> for HotkeyConflict {
    fn from(hotkey_conflict: &keybind_core_modification::hotkey::HotkeyConflict) -> Self {
        Self {
            slot_name: SlotName::from(hotkey_conflict.slot_name().clone()),
        }
    }
}

impl HotkeyConflict {
    pub fn slot_name(&self) -> &SlotName {
        &self.slot_name
    }
}
