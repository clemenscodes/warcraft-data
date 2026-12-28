use crate::ability::AbilityDefinition;
use crate::identity::ObjectIdentity;
use crate::object::Object;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct AbilityView<'catalog> {
    object: Object<'catalog>,
    definition: AbilityDefinition<'catalog>,
}

impl Layer for AbilityView<'_> {
    type Layer = ApplicationLayer;
}

impl ReadModel for AbilityView<'_> {}

impl<'catalog> From<(Object<'catalog>, AbilityDefinition<'catalog>)> for AbilityView<'catalog> {
    fn from((object, definition): (Object<'catalog>, AbilityDefinition<'catalog>)) -> Self {
        Self { object, definition }
    }
}

impl<'catalog> AbilityView<'catalog> {
    pub fn identity(&self) -> ObjectIdentity {
        self.object.identity()
    }

    pub fn maybe_name(&self) -> Option<&'catalog str> {
        self.object.names().first().map(String::as_str)
    }

    pub fn maybe_icon(&self) -> Option<&'catalog str> {
        self.object.icons().first().map(String::as_str)
    }

    pub fn icons(&self) -> &'catalog [String] {
        self.object.icons()
    }

    pub fn maybe_code(&self) -> Option<ObjectIdentity> {
        self.definition.maybe_code()
    }
}
