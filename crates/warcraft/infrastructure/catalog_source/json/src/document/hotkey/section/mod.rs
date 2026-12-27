use crate::document::default_value::DefaultValue;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_hotkey::{SectionHotkeys, SectionHotkeysBlueprint};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SectionHotkeysRecord {
    pub section: String,
    #[serde(default, skip_serializing_if = "DefaultValue::is_default_value")]
    pub hotkey: Option<String>,
    #[serde(default, skip_serializing_if = "DefaultValue::is_default_value")]
    pub off_hotkey: Option<String>,
    #[serde(default, skip_serializing_if = "DefaultValue::is_default_value")]
    pub research_hotkey: Option<String>,
}

impl Layer for SectionHotkeysRecord {
    type Layer = InfrastructureLayer;
}

impl From<&SectionHotkeys> for SectionHotkeysRecord {
    fn from(hotkeys: &SectionHotkeys) -> Self {
        Self {
            section: String::from(hotkeys.section()),
            hotkey: hotkeys.maybe_hotkey().map(String::from),
            off_hotkey: hotkeys.maybe_off_hotkey().map(String::from),
            research_hotkey: hotkeys.maybe_research_hotkey().map(String::from),
        }
    }
}

impl From<SectionHotkeysRecord> for SectionHotkeys {
    fn from(record: SectionHotkeysRecord) -> Self {
        let SectionHotkeysRecord {
            section,
            hotkey,
            off_hotkey,
            research_hotkey,
        } = record;
        Self::from(SectionHotkeysBlueprint {
            section,
            hotkey,
            off_hotkey,
            research_hotkey,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hotkeys_of_a_section_reads_from_its_text() {
        let text = r#"{"section":"ACbb","hotkey":"B","off_hotkey":"C","research_hotkey":"D"}"#;

        let hotkeys = SectionHotkeys::from(SectionHotkeysBlueprint {
            section: String::from("ACbb"),
            hotkey: Some(String::from("B")),
            off_hotkey: Some(String::from("C")),
            research_hotkey: Some(String::from("D")),
        });

        let record: SectionHotkeysRecord = serde_json::from_str(text).unwrap();

        assert_eq!(SectionHotkeysRecord::from(&hotkeys), record);
        assert_eq!(SectionHotkeys::from(record.clone()), hotkeys);
        assert_eq!(serde_json::to_string(&record).unwrap(), text);
    }
}
