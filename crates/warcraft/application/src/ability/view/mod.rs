use domain_driven_design_core::entity::Entity;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::read_model::ReadModel;
use warcraft_core_ability::AbilityDefinition;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_object::Object;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct AbilityView<'catalog> {
    object: &'catalog Object,
    definition: &'catalog AbilityDefinition,
}

impl Layer for AbilityView<'_> {
    type Layer = ApplicationLayer;
}

impl ReadModel for AbilityView<'_> {}

impl<'catalog> From<(&'catalog Object, &'catalog AbilityDefinition)> for AbilityView<'catalog> {
    fn from((object, definition): (&'catalog Object, &'catalog AbilityDefinition)) -> Self {
        Self { object, definition }
    }
}

impl<'catalog> AbilityView<'catalog> {
    pub fn identity(&self) -> ObjectIdentity {
        *self.object.identity()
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
