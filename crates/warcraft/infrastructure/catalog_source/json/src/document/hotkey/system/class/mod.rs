use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_hotkey::SystemHotkeyClass;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "SystemHotkeyClass", rename_all = "snake_case")]
pub enum SystemHotkeyClassRecord {
    Menu,
    ControlGroup,
    Game,
    Camera,
    Observer,
    Replay,
}

impl Layer for SystemHotkeyClassRecord {
    type Layer = InfrastructureLayer;
}
