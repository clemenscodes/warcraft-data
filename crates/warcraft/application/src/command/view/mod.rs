use domain_driven_design_core::entity::Entity;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::read_model::ReadModel;
use warcraft_core_command::CommandDefinition;
use warcraft_core_grid::Coordinate;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_object::Object;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct CommandView<'catalog> {
    object: &'catalog Object,
    definition: &'catalog CommandDefinition,
}

impl Layer for CommandView<'_> {
    type Layer = ApplicationLayer;
}

impl ReadModel for CommandView<'_> {}

impl<'catalog> From<(&'catalog Object, &'catalog CommandDefinition)> for CommandView<'catalog> {
    fn from((object, definition): (&'catalog Object, &'catalog CommandDefinition)) -> Self {
        Self { object, definition }
    }
}

impl<'catalog> CommandView<'catalog> {
    pub fn identity(&self) -> ObjectIdentity {
        *self.object.identity()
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
