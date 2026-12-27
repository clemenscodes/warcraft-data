use crate::document::coordinate::CoordinateRecord;
use crate::document::default_value::DefaultValue;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_command::{CommandBlueprint, CommandDefinition};
use warcraft_core_grid::Coordinate;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct CommandRecord {
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub default_button_position: Option<CoordinateRecord>,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub tip: Option<String>,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub ubertip: Option<String>,
}

impl Layer for CommandRecord {
    type Layer = InfrastructureLayer;
}

impl From<&CommandDefinition> for CommandRecord {
    fn from(command: &CommandDefinition) -> Self {
        let default_button_position = command.maybe_default_button_position();
        Self {
            default_button_position: default_button_position.map(CoordinateRecord::from),
            tip: command.maybe_tip().map(String::from),
            ubertip: command.maybe_ubertip().map(String::from),
        }
    }
}

impl From<CommandRecord> for CommandDefinition {
    fn from(record: CommandRecord) -> Self {
        let CommandRecord {
            default_button_position,
            tip,
            ubertip,
        } = record;
        Self::from(CommandBlueprint {
            default_button_position: default_button_position.map(Coordinate::from),
            tip,
            ubertip,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_reads_from_its_text() {
        let text = r#"{"default_button_position":"3,0","tip":"Attack","ubertip":"Attacks a target."}"#;
        let definition = CommandDefinition::from(CommandBlueprint {
            default_button_position: "3,0".parse().ok(),
            tip: Some(String::from("Attack")),
            ubertip: Some(String::from("Attacks a target.")),
        });

        let record: CommandRecord = serde_json::from_str(text).unwrap();

        assert_eq!(CommandDefinition::from(record), definition);
    }

    #[test]
    fn a_command_serializes_as_its_text() {
        let definition = CommandDefinition::from(CommandBlueprint {
            default_button_position: "3,0".parse().ok(),
            tip: Some(String::from("Attack")),
            ubertip: Some(String::from("Attacks a target.")),
        });

        let record = CommandRecord::from(&definition);

        let text = serde_json::to_string(&record).unwrap();
        assert_eq!(
            text,
            r#"{"default_button_position":"3,0","tip":"Attack","ubertip":"Attacks a target."}"#
        );
    }
}
