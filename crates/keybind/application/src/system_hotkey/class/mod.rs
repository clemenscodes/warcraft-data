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

impl From<keybind_core_system_hotkey::SystemHotkeyClass> for SystemHotkeyClass {
    fn from(system_hotkey_class: keybind_core_system_hotkey::SystemHotkeyClass) -> Self {
        match system_hotkey_class {
            keybind_core_system_hotkey::SystemHotkeyClass::Menu => Self::Menu,
            keybind_core_system_hotkey::SystemHotkeyClass::ControlGroup => Self::ControlGroup,
            keybind_core_system_hotkey::SystemHotkeyClass::Game => Self::Game,
            keybind_core_system_hotkey::SystemHotkeyClass::Camera => Self::Camera,
            keybind_core_system_hotkey::SystemHotkeyClass::Observer => Self::Observer,
            keybind_core_system_hotkey::SystemHotkeyClass::Replay => Self::Replay,
        }
    }
}

impl From<SystemHotkeyClass> for keybind_core_system_hotkey::SystemHotkeyClass {
    fn from(system_hotkey_class: SystemHotkeyClass) -> Self {
        match system_hotkey_class {
            SystemHotkeyClass::Menu => Self::Menu,
            SystemHotkeyClass::ControlGroup => Self::ControlGroup,
            SystemHotkeyClass::Game => Self::Game,
            SystemHotkeyClass::Camera => Self::Camera,
            SystemHotkeyClass::Observer => Self::Observer,
            SystemHotkeyClass::Replay => Self::Replay,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_of_a_system_hotkey_survives_the_core() {
        let system_hotkey_classes = [
            SystemHotkeyClass::Menu,
            SystemHotkeyClass::ControlGroup,
            SystemHotkeyClass::Game,
            SystemHotkeyClass::Camera,
            SystemHotkeyClass::Observer,
            SystemHotkeyClass::Replay,
        ];

        let core_system_hotkey_classes = system_hotkey_classes
            .map(keybind_core_system_hotkey::SystemHotkeyClass::from);

        assert_eq!(
            core_system_hotkey_classes.map(SystemHotkeyClass::from),
            system_hotkey_classes
        );
    }
}
