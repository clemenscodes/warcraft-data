use crate::system_hotkey::effective_hotkey::EffectiveHotkey;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::read_model::ReadModel;
use keybind_core_custom_keys::CustomKeys;
use warcraft_core_hotkey::{HotkeyContext, SystemHotkey};
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SystemHotkeyView {
    section: ObjectIdentity,
    comment: String,
    effective_hotkey: EffectiveHotkey,
    context: HotkeyContext,
}

impl Layer for SystemHotkeyView {
    type Layer = ApplicationLayer;
}

impl ReadModel for SystemHotkeyView {}

impl From<(&SystemHotkey, &CustomKeys)> for SystemHotkeyView {
    fn from((system_hotkey, custom_keys): (&SystemHotkey, &CustomKeys)) -> Self {
        Self {
            section: system_hotkey.section(),
            comment: String::from(system_hotkey.comment()),
            effective_hotkey: EffectiveHotkey::from((system_hotkey, custom_keys)),
            context: system_hotkey.resolve_context(),
        }
    }
}

impl SystemHotkeyView {
    pub fn section(&self) -> ObjectIdentity {
        self.section
    }

    pub fn comment(&self) -> &str {
        &self.comment
    }

    pub fn effective_hotkey(&self) -> EffectiveHotkey {
        self.effective_hotkey
    }

    pub fn context(&self) -> HotkeyContext {
        self.context
    }
}
