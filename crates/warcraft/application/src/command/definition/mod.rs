use crate::grid::Coordinate;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct CommandDefinition<'catalog> {
    command: &'catalog warcraft_core_object::CommandDefinition,
}

impl Layer for CommandDefinition<'_> {
    type Layer = ApplicationLayer;
}

impl ReadModel for CommandDefinition<'_> {}

impl<'catalog> From<&'catalog warcraft_core_object::CommandDefinition>
    for CommandDefinition<'catalog>
{
    fn from(command: &'catalog warcraft_core_object::CommandDefinition) -> Self {
        Self { command }
    }
}

impl<'catalog> CommandDefinition<'catalog> {
    pub fn maybe_default_button_position(&self) -> Option<Coordinate> {
        let position = self.command.maybe_default_button_position();
        position.map(Coordinate::from)
    }

    pub fn maybe_tip(&self) -> Option<&'catalog str> {
        self.command.maybe_tip()
    }

    pub fn maybe_ubertip(&self) -> Option<&'catalog str> {
        self.command.maybe_ubertip()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::record::object::definition::command::CommandRecord;
    use crate::grid::{Column, Row};

    #[test]
    fn a_command_reads_as_its_record_states() {
        let record = CommandRecord {
            default_button_position: Some(Coordinate::from((Column::RightEdge, Row::Top))),
            tip: Some(String::from("Attack")),
            ubertip: Some(String::from("Attacks a target.")),
        };
        let core_definition = warcraft_core_object::CommandDefinition::from(record);

        let definition = CommandDefinition::from(&core_definition);

        assert_eq!(
            definition.maybe_default_button_position(),
            Some(Coordinate::from((Column::RightEdge, Row::Top)))
        );
        assert_eq!(definition.maybe_tip(), Some("Attack"));
        assert_eq!(definition.maybe_ubertip(), Some("Attacks a target."));
    }
}
