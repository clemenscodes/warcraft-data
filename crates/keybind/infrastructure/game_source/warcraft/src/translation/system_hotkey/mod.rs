use domain_driven_design_application::anti_corruption_layer::AntiCorruptionLayer;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use keybind_application::game::record::system_hotkey::SystemHotkeyRecord;
use keybind_application::identity::ObjectIdentity;
use keybind_application::system_hotkey::{HotkeyModifier, SystemHotkeyClass};
use warcraft_application::catalog::record::hotkey::system;
use warcraft_application::hotkey;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct SystemHotkeyTranslation {
    system_hotkey: system::SystemHotkeyRecord<'static>,
}

impl Layer for SystemHotkeyTranslation {
    type Layer = InfrastructureLayer;
}

impl AntiCorruptionLayer for SystemHotkeyTranslation {}

impl From<system::SystemHotkeyRecord<'static>> for SystemHotkeyTranslation {
    fn from(system_hotkey: system::SystemHotkeyRecord<'static>) -> Self {
        Self { system_hotkey }
    }
}

impl SystemHotkeyTranslation {
    fn translate_class(class: hotkey::SystemHotkeyClass) -> SystemHotkeyClass {
        match class {
            hotkey::SystemHotkeyClass::Menu => SystemHotkeyClass::Menu,
            hotkey::SystemHotkeyClass::ControlGroup => SystemHotkeyClass::ControlGroup,
            hotkey::SystemHotkeyClass::Game => SystemHotkeyClass::Game,
            hotkey::SystemHotkeyClass::Camera => SystemHotkeyClass::Camera,
            hotkey::SystemHotkeyClass::Observer => SystemHotkeyClass::Observer,
            hotkey::SystemHotkeyClass::Replay => SystemHotkeyClass::Replay,
        }
    }

    fn translate_modifier(modifier: hotkey::HotkeyModifier) -> HotkeyModifier {
        match modifier {
            hotkey::HotkeyModifier::Absence => HotkeyModifier::Absence,
            hotkey::HotkeyModifier::Alt => HotkeyModifier::Alt,
            hotkey::HotkeyModifier::Control => HotkeyModifier::Control,
            hotkey::HotkeyModifier::ControlOrAlt => HotkeyModifier::ControlOrAlt,
            hotkey::HotkeyModifier::Shift => HotkeyModifier::Shift,
        }
    }
}

impl From<SystemHotkeyTranslation> for SystemHotkeyRecord {
    fn from(translation: SystemHotkeyTranslation) -> Self {
        let system::SystemHotkeyRecord {
            section,
            comment,
            default_key_code,
            default_modifier,
            class,
        } = translation.system_hotkey;
        Self {
            section: ObjectIdentity::from(section),
            comment,
            default_key_code,
            default_modifier: SystemHotkeyTranslation::translate_modifier(default_modifier),
            class: SystemHotkeyTranslation::translate_class(class),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_has_its_counterpart() {
        let classes = [
            hotkey::SystemHotkeyClass::Menu,
            hotkey::SystemHotkeyClass::ControlGroup,
            hotkey::SystemHotkeyClass::Game,
            hotkey::SystemHotkeyClass::Camera,
            hotkey::SystemHotkeyClass::Observer,
            hotkey::SystemHotkeyClass::Replay,
        ];

        let counterparts = classes.map(SystemHotkeyTranslation::translate_class);

        let expectation = [
            SystemHotkeyClass::Menu,
            SystemHotkeyClass::ControlGroup,
            SystemHotkeyClass::Game,
            SystemHotkeyClass::Camera,
            SystemHotkeyClass::Observer,
            SystemHotkeyClass::Replay,
        ];
        assert_eq!(counterparts, expectation);
    }

    #[test]
    fn every_modifier_has_its_counterpart() {
        let modifiers = [
            hotkey::HotkeyModifier::Absence,
            hotkey::HotkeyModifier::Alt,
            hotkey::HotkeyModifier::Control,
            hotkey::HotkeyModifier::ControlOrAlt,
            hotkey::HotkeyModifier::Shift,
        ];

        let counterparts = modifiers.map(SystemHotkeyTranslation::translate_modifier);

        let expectation = [
            HotkeyModifier::Absence,
            HotkeyModifier::Alt,
            HotkeyModifier::Control,
            HotkeyModifier::ControlOrAlt,
            HotkeyModifier::Shift,
        ];
        assert_eq!(counterparts, expectation);
    }

    #[test]
    fn a_system_hotkey_retains_its_section_and_its_key() {
        let system_hotkey = system::SystemHotkeyRecord {
            section: "itm1",
            comment: String::from("Item 1"),
            default_key_code: 103,
            default_modifier: hotkey::HotkeyModifier::Absence,
            class: hotkey::SystemHotkeyClass::Game,
        };

        let hotkey_record = SystemHotkeyRecord::from(SystemHotkeyTranslation::from(system_hotkey));

        assert_eq!(hotkey_record.section, ObjectIdentity::new("itm1"));
        assert_eq!(hotkey_record.comment, "Item 1");
        assert_eq!(hotkey_record.default_key_code, 103);
    }
}
