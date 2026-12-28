use crate::custom_keys::binding::button::ButtonBinding;
use crate::hotkey::ButtonRole;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct AbilityBinding<'keys> {
    content: &'keys keybind_core_binding::ability::AbilityBinding,
}

impl Layer for AbilityBinding<'_> {
    type Layer = ApplicationLayer;
}

impl ReadModel for AbilityBinding<'_> {}

impl<'keys> From<&'keys keybind_core_binding::ability::AbilityBinding> for AbilityBinding<'keys> {
    fn from(content: &'keys keybind_core_binding::ability::AbilityBinding) -> Self {
        Self { content }
    }
}

impl<'keys> AbilityBinding<'keys> {
    pub fn select_button(&self, button_role: ButtonRole) -> ButtonBinding<'keys> {
        let core_role = keybind_core_hotkey::ButtonRole::from(button_role);
        ButtonBinding::from(self.content.select_button(core_role))
    }

    pub fn maybe_icon(&self) -> Option<&'keys str> {
        self.content.maybe_icon()
    }

    pub fn maybe_off_icon(&self) -> Option<&'keys str> {
        self.content.maybe_off_icon()
    }
}
