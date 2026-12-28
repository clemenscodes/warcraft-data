use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::system_hotkey;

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

impl From<system_hotkey::SystemHotkeyClass> for SystemHotkeyClass {
    fn from(system_hotkey_class: system_hotkey::SystemHotkeyClass) -> Self {
        match system_hotkey_class {
            system_hotkey::SystemHotkeyClass::Menu => Self::Menu,
            system_hotkey::SystemHotkeyClass::ControlGroup => Self::ControlGroup,
            system_hotkey::SystemHotkeyClass::Game => Self::Game,
            system_hotkey::SystemHotkeyClass::Camera => Self::Camera,
            system_hotkey::SystemHotkeyClass::Observer => Self::Observer,
            system_hotkey::SystemHotkeyClass::Replay => Self::Replay,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_system_hotkey_class_of_the_core_has_its_counterpart() {
        let system_hotkey_classes = [
            system_hotkey::SystemHotkeyClass::Menu,
            system_hotkey::SystemHotkeyClass::ControlGroup,
            system_hotkey::SystemHotkeyClass::Game,
            system_hotkey::SystemHotkeyClass::Camera,
            system_hotkey::SystemHotkeyClass::Observer,
            system_hotkey::SystemHotkeyClass::Replay,
        ];

        let counterparts = system_hotkey_classes.map(SystemHotkeyClass::from);

        assert_eq!(
            counterparts,
            [
                SystemHotkeyClass::Menu,
                SystemHotkeyClass::ControlGroup,
                SystemHotkeyClass::Game,
                SystemHotkeyClass::Camera,
                SystemHotkeyClass::Observer,
                SystemHotkeyClass::Replay,
            ]
        );
    }
}
