use crate::identity::ObjectIdentity;
use crate::system_hotkey::{HotkeyModifier, SystemHotkeyClass};
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use keybind_core_system_hotkey::{SystemHotkey, SystemHotkeyBlueprint};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SystemHotkeyRecord {
    pub section: ObjectIdentity,
    pub comment: String,
    pub default_key_code: u32,
    pub default_modifier: HotkeyModifier,
    pub class: SystemHotkeyClass,
}

impl Layer for SystemHotkeyRecord {
    type Layer = ApplicationLayer;
}

impl From<SystemHotkeyRecord> for SystemHotkey {
    fn from(hotkey_record: SystemHotkeyRecord) -> Self {
        let SystemHotkeyRecord {
            section,
            comment,
            default_key_code,
            default_modifier,
            class,
        } = hotkey_record;
        Self::from(SystemHotkeyBlueprint {
            section: keybind_core_identity::ObjectIdentity::from(section),
            comment,
            default_key_code,
            default_modifier: keybind_core_system_hotkey::HotkeyModifier::from(default_modifier),
            class: keybind_core_system_hotkey::SystemHotkeyClass::from(class),
        })
    }
}
