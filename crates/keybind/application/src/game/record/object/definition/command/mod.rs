use crate::coordinate::Coordinate;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use keybind_core_object::{CommandBlueprint, CommandDefinition};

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
    fn from(command_record: CommandRecord) -> Self {
        let CommandRecord {
            default_button_position,
            tip,
            ubertip,
        } = command_record;
        Self::from(CommandBlueprint {
            default_button_position: default_button_position
                .map(keybind_core_grid::Coordinate::from),
            tip,
            ubertip,
        })
    }
}
