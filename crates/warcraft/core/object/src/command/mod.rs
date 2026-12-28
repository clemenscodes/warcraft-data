mod blueprint;

pub use blueprint::CommandBlueprint;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_grid::Coordinate;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CommandDefinition {
    blueprint: CommandBlueprint,
}

impl Layer for CommandDefinition {
    type Layer = DomainLayer;
}

impl ValueObject for CommandDefinition {}

impl From<CommandBlueprint> for CommandDefinition {
    fn from(blueprint: CommandBlueprint) -> Self {
        Self { blueprint }
    }
}

impl CommandDefinition {
    pub fn maybe_default_button_position(&self) -> Option<Coordinate> {
        self.blueprint.default_button_position
    }

    pub fn maybe_tip(&self) -> Option<&str> {
        self.blueprint.tip.as_deref()
    }

    pub fn maybe_ubertip(&self) -> Option<&str> {
        self.blueprint.ubertip.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;

    use warcraft_core_grid::{Column, Row};

    #[test]
    fn a_command_contains_its_position_and_its_texts() {
        let coordinate = Coordinate::from((Column::LeftEdge, Row::Top));
        let blueprint = CommandBlueprint {
            default_button_position: Some(coordinate),
            tip: Some(String::from("Move")),
            ubertip: Some(String::from("Orders the unit to move.")),
        };

        let command = CommandDefinition::from(blueprint);

        assert_eq!(command.maybe_default_button_position(), Some(coordinate));
        assert_eq!(command.maybe_tip(), Some("Move"));
        assert_eq!(command.maybe_ubertip(), Some("Orders the unit to move."));
    }
}
