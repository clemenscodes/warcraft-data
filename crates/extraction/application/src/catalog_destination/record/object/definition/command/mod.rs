use crate::catalog_destination::record::coordinate::Coordinate;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::objects::object::definition::command;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CommandRecord {
    pub default_button_position: Option<Coordinate>,
    pub tip: Option<String>,
    pub ubertip: Option<String>,
}

impl Layer for CommandRecord {
    type Layer = ApplicationLayer;
}

impl From<command::CommandRecord> for CommandRecord {
    fn from(record: command::CommandRecord) -> Self {
        let command::CommandRecord {
            default_button_position,
            tip,
            ubertip,
        } = record;
        Self {
            default_button_position: default_button_position.map(Coordinate::from),
            tip,
            ubertip,
        }
    }
}
