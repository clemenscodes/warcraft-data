pub mod class;
pub mod modifier;

use class::SystemHotkeyClass;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::system_hotkey;
use modifier::HotkeyModifier;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SystemHotkeyRecord {
    pub section: String,
    pub comment: String,
    pub default_key_code: u32,
    pub default_modifier: HotkeyModifier,
    pub class: SystemHotkeyClass,
}

impl Layer for SystemHotkeyRecord {
    type Layer = ApplicationLayer;
}

impl From<system_hotkey::SystemHotkeyRecord> for SystemHotkeyRecord {
    fn from(record: system_hotkey::SystemHotkeyRecord) -> Self {
        let system_hotkey::SystemHotkeyRecord {
            section,
            comment,
            default_key_code,
            default_modifier,
            class,
        } = record;
        Self {
            section: String::from(section),
            comment,
            default_key_code,
            default_modifier: HotkeyModifier::from(default_modifier),
            class: SystemHotkeyClass::from(class),
        }
    }
}
