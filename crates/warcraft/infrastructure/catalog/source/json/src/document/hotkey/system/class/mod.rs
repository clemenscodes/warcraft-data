use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::hotkey::SystemHotkeyClass;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "SystemHotkeyClass", rename_all = "snake_case")]
pub enum SystemHotkeyClassDocument {
    Menu,
    ControlGroup,
    Game,
    Camera,
    Observer,
    Replay,
}

impl Layer for SystemHotkeyClassDocument {
    type Layer = InfrastructureLayer;
}
