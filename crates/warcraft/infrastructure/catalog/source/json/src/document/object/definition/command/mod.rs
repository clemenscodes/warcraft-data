use crate::document::coordinate::CoordinateDocument;
use crate::document::default_value::DefaultValue;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::catalog::record::object::definition::command::CommandRecord;
use warcraft_application::grid::Coordinate;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct CommandDocument {
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub default_button_position: Option<CoordinateDocument>,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub tip: Option<String>,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub ubertip: Option<String>,
}

impl Layer for CommandDocument {
    type Layer = InfrastructureLayer;
}

impl From<CommandRecord> for CommandDocument {
    fn from(record: CommandRecord) -> Self {
        let CommandRecord {
            default_button_position,
            tip,
            ubertip,
        } = record;
        Self {
            default_button_position: default_button_position.map(CoordinateDocument::from),
            tip,
            ubertip,
        }
    }
}

impl From<CommandDocument> for CommandRecord {
    fn from(document: CommandDocument) -> Self {
        let CommandDocument {
            default_button_position,
            tip,
            ubertip,
        } = document;
        Self {
            default_button_position: default_button_position.map(Coordinate::from),
            tip,
            ubertip,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use warcraft_application::grid::{Column, Row};

    const DOCUMENT_TEXT: &str = r#"{"default_button_position":"3,0","tip":"Attack","ubertip":"Attacks a target."}"#;

    mod fixture {
        use super::*;

        pub(super) fn record_factory() -> CommandRecord {
            CommandRecord {
                default_button_position: Some(Coordinate::from((Column::RightEdge, Row::Top))),
                tip: Some(String::from("Attack")),
                ubertip: Some(String::from("Attacks a target.")),
            }
        }
    }

    #[test]
    fn a_command_reads_from_its_text() {
        let record = fixture::record_factory();

        let document: CommandDocument = serde_json::from_str(DOCUMENT_TEXT).unwrap();

        assert_eq!(CommandRecord::from(document), record);
    }

    #[test]
    fn a_command_serializes_as_its_text() {
        let record = fixture::record_factory();

        let document = CommandDocument::from(record);

        let text = serde_json::to_string(&document).unwrap();
        assert_eq!(text, DOCUMENT_TEXT);
    }
}
