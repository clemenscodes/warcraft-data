pub mod class;
pub mod modifier;

use crate::document::default_value::DefaultValue;
use class::SystemHotkeyClassRecord;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use modifier::HotkeyModifierRecord;
use serde::{Deserialize, Serialize};
use warcraft_core_hotkey::{
    HotkeyModifier, SystemHotkey, SystemHotkeyBlueprint, SystemHotkeyClass,
};
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SystemHotkeyRecord<'text> {
    pub section: &'text str,
    pub comment: String,
    pub default_key_code: u32,
    #[serde(
        default,
        with = "HotkeyModifierRecord",
        skip_serializing_if = "DefaultValue::is_default_value"
    )]
    pub default_modifier: HotkeyModifier,
    #[serde(with = "SystemHotkeyClassRecord")]
    pub class: SystemHotkeyClass,
}

impl Layer for SystemHotkeyRecord<'_> {
    type Layer = InfrastructureLayer;
}

impl From<SystemHotkeyRecord<'static>> for SystemHotkey {
    fn from(record: SystemHotkeyRecord<'static>) -> Self {
        let SystemHotkeyRecord {
            section,
            comment,
            default_key_code,
            default_modifier,
            class,
        } = record;
        Self::from(SystemHotkeyBlueprint {
            section: ObjectIdentity::from(section),
            comment,
            default_key_code,
            default_modifier,
            class,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_system_hotkey_reads_from_its_text() {
        let text = r#"{"section":"itm1","comment":"Item slot 1","default_key_code":103,"default_modifier":"control_or_alt","class":"game"}"#;

        let record: SystemHotkeyRecord<'static> = serde_json::from_str(text).unwrap();

        let hotkey = SystemHotkey::from(record.clone());
        assert_eq!(hotkey.section().text(), "itm1");
        assert_eq!(hotkey.comment(), "Item slot 1");
        assert_eq!(hotkey.default_key_code(), 103);
        assert_eq!(hotkey.default_modifier(), HotkeyModifier::ControlOrAlt);
        assert_eq!(hotkey.class(), SystemHotkeyClass::Game);
        assert_eq!(serde_json::to_string(&record).unwrap(), text);
    }
}
