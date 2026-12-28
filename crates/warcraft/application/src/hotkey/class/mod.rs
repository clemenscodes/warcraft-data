use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum SystemHotkeyClass {
    Menu,
    ControlGroup,
    Game,
    Camera,
    Observer,
    Replay,
}

impl Layer for SystemHotkeyClass {
    type Layer = ApplicationLayer;
}
