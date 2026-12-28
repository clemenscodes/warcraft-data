use crate::ability::AbilityBinding;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_hotkey::AbilityIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct AbilityEntry<'binding> {
    ability_identity: AbilityIdentity,
    ability_binding: &'binding AbilityBinding,
}

impl Layer for AbilityEntry<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for AbilityEntry<'_> {}

impl<'binding> AbilityEntry<'binding> {
    pub fn ability_identity(&self) -> AbilityIdentity {
        self.ability_identity
    }

    pub fn ability_binding(&self) -> &'binding AbilityBinding {
        self.ability_binding
    }
}

impl<'binding> From<(AbilityIdentity, &'binding AbilityBinding)> for AbilityEntry<'binding> {
    fn from(
        (ability_identity, ability_binding): (AbilityIdentity, &'binding AbilityBinding),
    ) -> Self {
        Self {
            ability_identity,
            ability_binding,
        }
    }
}
