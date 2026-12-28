use crate::hotkey::{HotkeyModifier, SystemHotkeyClass};
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SystemHotkeyRecord<'text> {
    pub section: &'text str,
    pub comment: String,
    pub default_key_code: u32,
    pub default_modifier: HotkeyModifier,
    pub class: SystemHotkeyClass,
}

impl Layer for SystemHotkeyRecord<'_> {
    type Layer = ApplicationLayer;
}
