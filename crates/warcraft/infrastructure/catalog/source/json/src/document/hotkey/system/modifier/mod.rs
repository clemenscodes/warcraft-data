use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::hotkey::HotkeyModifier;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "HotkeyModifier", rename_all = "snake_case")]
pub enum HotkeyModifierDocument {
    Absence,
    Alt,
    Control,
    ControlOrAlt,
    Shift,
}

impl Layer for HotkeyModifierDocument {
    type Layer = InfrastructureLayer;
}
