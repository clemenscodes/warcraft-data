use crate::hotkey::Hotkey;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct CommandBinding<'keys> {
    content: &'keys keybind_core_binding::command::CommandBinding,
}

impl Layer for CommandBinding<'_> {
    type Layer = ApplicationLayer;
}

impl ReadModel for CommandBinding<'_> {}

impl<'keys> From<&'keys keybind_core_binding::command::CommandBinding> for CommandBinding<'keys> {
    fn from(content: &'keys keybind_core_binding::command::CommandBinding) -> Self {
        Self { content }
    }
}

impl<'keys> CommandBinding<'keys> {
    pub fn maybe_hotkey(&self) -> Option<Hotkey> {
        self.content.maybe_hotkey().map(Hotkey::from)
    }

    pub fn maybe_tip(&self) -> Option<&'keys str> {
        self.content.maybe_tip()
    }
}
