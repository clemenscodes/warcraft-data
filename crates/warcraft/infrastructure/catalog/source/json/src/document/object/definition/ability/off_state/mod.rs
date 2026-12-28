use crate::document::coordinate::CoordinateDocument;
use crate::document::default_value::DefaultValue;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::catalog::record::object::definition::ability::off_state::OffStateRecord;
use warcraft_application::grid::Coordinate;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct OffStateDocument {
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub button_position: Option<CoordinateDocument>,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub tip: Option<String>,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub ubertip: Option<String>,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub icon: Option<String>,
}

impl Layer for OffStateDocument {
    type Layer = InfrastructureLayer;
}

impl From<OffStateRecord> for OffStateDocument {
    fn from(record: OffStateRecord) -> Self {
        let OffStateRecord {
            button_position,
            tip,
            ubertip,
            icon,
        } = record;
        Self {
            button_position: button_position.map(CoordinateDocument::from),
            tip,
            ubertip,
            icon,
        }
    }
}

impl From<OffStateDocument> for OffStateRecord {
    fn from(document: OffStateDocument) -> Self {
        let OffStateDocument {
            button_position,
            tip,
            ubertip,
            icon,
        } = document;
        Self {
            button_position: button_position.map(Coordinate::from),
            tip,
            ubertip,
            icon,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use warcraft_application::grid::{Column, Row};

    const DOCUMENT_TEXT: &str = r#"{"button_position":"3,1","tip":"Stop","ubertip":"Stops the spell.","icon":"commandbuttons/btnstop.blp"}"#;

    mod fixture {
        use super::*;

        pub(super) fn record_factory() -> OffStateRecord {
            OffStateRecord {
                button_position: Some(Coordinate::from((Column::RightEdge, Row::Middle))),
                tip: Some(String::from("Stop")),
                ubertip: Some(String::from("Stops the spell.")),
                icon: Some(String::from("commandbuttons/btnstop.blp")),
            }
        }
    }

    #[test]
    fn an_off_state_reads_from_its_text() {
        let record = fixture::record_factory();

        let document: OffStateDocument = serde_json::from_str(DOCUMENT_TEXT).unwrap();

        assert_eq!(OffStateRecord::from(document), record);
    }

    #[test]
    fn an_off_state_serializes_as_its_text() {
        let record = fixture::record_factory();

        let document = OffStateDocument::from(record);

        let text = serde_json::to_string(&document).unwrap();
        assert_eq!(text, DOCUMENT_TEXT);
    }
}
