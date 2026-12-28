use crate::custom_keys::binding::ability::AbilityBinding;
use crate::hotkey::AbilityIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct AbilityEntry<'keys> {
    content: keybind_core_binding::ability::AbilityEntry<'keys>,
}

impl Layer for AbilityEntry<'_> {
    type Layer = ApplicationLayer;
}

impl ReadModel for AbilityEntry<'_> {}

impl<'keys> From<keybind_core_binding::ability::AbilityEntry<'keys>> for AbilityEntry<'keys> {
    fn from(content: keybind_core_binding::ability::AbilityEntry<'keys>) -> Self {
        Self { content }
    }
}

impl<'keys> AbilityEntry<'keys> {
    pub fn ability_identity(&self) -> AbilityIdentity {
        AbilityIdentity::from(self.content.ability_identity())
    }

    pub fn ability_binding(&self) -> AbilityBinding<'keys> {
        AbilityBinding::from(self.content.ability_binding())
    }
}
