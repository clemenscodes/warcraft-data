use crate::command::CommandDefinition;
use crate::grid::Coordinate;
use crate::identity::ObjectIdentity;
use crate::object::Object;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct CommandView<'catalog> {
    object: Object<'catalog>,
    definition: CommandDefinition<'catalog>,
}

impl Layer for CommandView<'_> {
    type Layer = ApplicationLayer;
}

impl ReadModel for CommandView<'_> {}

impl<'catalog> From<(Object<'catalog>, CommandDefinition<'catalog>)> for CommandView<'catalog> {
    fn from((object, definition): (Object<'catalog>, CommandDefinition<'catalog>)) -> Self {
        Self { object, definition }
    }
}

impl<'catalog> CommandView<'catalog> {
    pub fn identity(&self) -> ObjectIdentity {
        self.object.identity()
    }

    pub fn maybe_name(&self) -> Option<&'catalog str> {
        self.object.names().first().map(String::as_str)
    }

    pub fn maybe_tip(&self) -> Option<&'catalog str> {
        self.definition.maybe_tip()
    }

    pub fn maybe_default_button_position(&self) -> Option<Coordinate> {
        self.definition.maybe_default_button_position()
    }
}
