pub mod class;
pub mod modifier;

use crate::document::default_value::DefaultValue;
use class::SystemHotkeyClassDocument;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use modifier::HotkeyModifierDocument;
use serde::{Deserialize, Serialize};
use warcraft_application::catalog::record::hotkey::system::SystemHotkeyRecord;
use warcraft_application::hotkey::{HotkeyModifier, SystemHotkeyClass};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SystemHotkeyDocument<'text> {
    pub section: &'text str,
    pub comment: String,
    pub default_key_code: u32,
    #[serde(
        default,
        with = "HotkeyModifierDocument",
        skip_serializing_if = "DefaultValue::is_default_value"
    )]
    pub default_modifier: HotkeyModifier,
    #[serde(with = "SystemHotkeyClassDocument")]
    pub class: SystemHotkeyClass,
}

impl Layer for SystemHotkeyDocument<'_> {
    type Layer = InfrastructureLayer;
}

impl<'text> From<SystemHotkeyRecord<'text>> for SystemHotkeyDocument<'text> {
    fn from(record: SystemHotkeyRecord<'text>) -> Self {
        let SystemHotkeyRecord {
            section,
            comment,
            default_key_code,
            default_modifier,
            class,
        } = record;
        Self {
            section,
            comment,
            default_key_code,
            default_modifier,
            class,
        }
    }
}

impl<'text> From<SystemHotkeyDocument<'text>> for SystemHotkeyRecord<'text> {
    fn from(document: SystemHotkeyDocument<'text>) -> Self {
        let SystemHotkeyDocument {
            section,
            comment,
            default_key_code,
            default_modifier,
            class,
        } = document;
        Self {
            section,
            comment,
            default_key_code,
            default_modifier,
            class,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOCUMENT_TEXT: &str = r#"{"section":"itm1","comment":"Item slot 1","default_key_code":103,"default_modifier":"control_or_alt","class":"game"}"#;

    mod fixture {
        use super::*;

        pub(super) fn record_factory() -> SystemHotkeyRecord<'static> {
            SystemHotkeyRecord {
                section: "itm1",
                comment: String::from("Item slot 1"),
                default_key_code: 103,
                default_modifier: HotkeyModifier::ControlOrAlt,
                class: SystemHotkeyClass::Game,
            }
        }
    }

    #[test]
    fn a_system_hotkey_reads_from_its_text() {
        let record = fixture::record_factory();

        let document: SystemHotkeyDocument<'static> = serde_json::from_str(DOCUMENT_TEXT).unwrap();

        assert_eq!(SystemHotkeyRecord::from(document), record);
    }

    #[test]
    fn a_system_hotkey_serializes_as_its_text() {
        let record = fixture::record_factory();

        let document = SystemHotkeyDocument::from(record);

        let text = serde_json::to_string(&document).unwrap();
        assert_eq!(text, DOCUMENT_TEXT);
    }
}
