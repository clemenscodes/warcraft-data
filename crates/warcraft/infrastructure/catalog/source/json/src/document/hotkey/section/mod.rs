use crate::document::default_value::DefaultValue;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::catalog::record::hotkey::section::SectionHotkeysRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SectionHotkeysDocument {
    pub section: String,
    #[serde(default, skip_serializing_if = "DefaultValue::is_default_value")]
    pub hotkey: Option<String>,
    #[serde(default, skip_serializing_if = "DefaultValue::is_default_value")]
    pub off_hotkey: Option<String>,
    #[serde(default, skip_serializing_if = "DefaultValue::is_default_value")]
    pub research_hotkey: Option<String>,
}

impl Layer for SectionHotkeysDocument {
    type Layer = InfrastructureLayer;
}

impl From<SectionHotkeysRecord> for SectionHotkeysDocument {
    fn from(record: SectionHotkeysRecord) -> Self {
        let SectionHotkeysRecord {
            section,
            hotkey,
            off_hotkey,
            research_hotkey,
        } = record;
        Self {
            section,
            hotkey,
            off_hotkey,
            research_hotkey,
        }
    }
}

impl From<SectionHotkeysDocument> for SectionHotkeysRecord {
    fn from(document: SectionHotkeysDocument) -> Self {
        let SectionHotkeysDocument {
            section,
            hotkey,
            off_hotkey,
            research_hotkey,
        } = document;
        Self {
            section,
            hotkey,
            off_hotkey,
            research_hotkey,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOCUMENT_TEXT: &str = r#"{"section":"ACbb","hotkey":"B","off_hotkey":"C","research_hotkey":"D"}"#;

    mod fixture {
        use super::*;

        pub(super) fn record_factory() -> SectionHotkeysRecord {
            SectionHotkeysRecord {
                section: String::from("ACbb"),
                hotkey: Some(String::from("B")),
                off_hotkey: Some(String::from("C")),
                research_hotkey: Some(String::from("D")),
            }
        }
    }

    #[test]
    fn a_section_reads_from_its_text() {
        let record = fixture::record_factory();

        let document: SectionHotkeysDocument = serde_json::from_str(DOCUMENT_TEXT).unwrap();

        assert_eq!(SectionHotkeysRecord::from(document), record);
    }

    #[test]
    fn a_section_serializes_as_its_text() {
        let record = fixture::record_factory();

        let document = SectionHotkeysDocument::from(record);

        let text = serde_json::to_string(&document).unwrap();
        assert_eq!(text, DOCUMENT_TEXT);
    }
}
