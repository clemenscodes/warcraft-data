use crate::grid::Coordinate;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use warcraft_core_object::{CommandBlueprint, CommandDefinition};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CommandRecord {
    pub default_button_position: Option<Coordinate>,
    pub tip: Option<String>,
    pub ubertip: Option<String>,
}

impl Layer for CommandRecord {
    type Layer = ApplicationLayer;
}

impl From<CommandRecord> for CommandDefinition {
    fn from(record: CommandRecord) -> Self {
        let CommandRecord {
            default_button_position,
            tip,
            ubertip,
        } = record;
        Self::from(CommandBlueprint {
            default_button_position: default_button_position
                .map(warcraft_core_grid::Coordinate::from),
            tip,
            ubertip,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{Column, Row};

    #[test]
    fn the_record_of_a_command_converts_into_its_counterpart_of_the_core() {
        let record = CommandRecord {
            default_button_position: Some(Coordinate::from((Column::RightEdge, Row::Top))),
            tip: Some(String::from("Attack")),
            ubertip: Some(String::from("Attacks a target.")),
        };

        let counterpart = CommandDefinition::from(record);

        let expectation = CommandDefinition::from(CommandBlueprint {
            default_button_position: "3,0".parse().ok(),
            tip: Some(String::from("Attack")),
            ubertip: Some(String::from("Attacks a target.")),
        });
        assert_eq!(counterpart, expectation);
    }
}
