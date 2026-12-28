use domain_driven_design_application::anti_corruption_layer::AntiCorruptionLayer;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use extraction_application::catalog_destination::record::system_hotkey;
use extraction_application::catalog_destination::record::system_hotkey::{class, modifier};
use warcraft_application::catalog::record::hotkey::system::SystemHotkeyRecord;
use warcraft_application::hotkey::{HotkeyModifier, SystemHotkeyClass};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct SystemHotkeyTranslation<'record> {
    system_hotkey: &'record system_hotkey::SystemHotkeyRecord,
}

impl Layer for SystemHotkeyTranslation<'_> {
    type Layer = InfrastructureLayer;
}

impl AntiCorruptionLayer for SystemHotkeyTranslation<'_> {}

impl<'record> From<&'record system_hotkey::SystemHotkeyRecord>
    for SystemHotkeyTranslation<'record>
{
    fn from(system_hotkey: &'record system_hotkey::SystemHotkeyRecord) -> Self {
        Self { system_hotkey }
    }
}

impl SystemHotkeyTranslation<'_> {
    fn translate_class(class: class::SystemHotkeyClass) -> SystemHotkeyClass {
        match class {
            class::SystemHotkeyClass::Menu => SystemHotkeyClass::Menu,
            class::SystemHotkeyClass::ControlGroup => SystemHotkeyClass::ControlGroup,
            class::SystemHotkeyClass::Game => SystemHotkeyClass::Game,
            class::SystemHotkeyClass::Camera => SystemHotkeyClass::Camera,
            class::SystemHotkeyClass::Observer => SystemHotkeyClass::Observer,
            class::SystemHotkeyClass::Replay => SystemHotkeyClass::Replay,
        }
    }

    fn translate_modifier(modifier: modifier::HotkeyModifier) -> HotkeyModifier {
        match modifier {
            modifier::HotkeyModifier::Absence => HotkeyModifier::Absence,
            modifier::HotkeyModifier::Alt => HotkeyModifier::Alt,
            modifier::HotkeyModifier::Control => HotkeyModifier::Control,
            modifier::HotkeyModifier::ControlOrAlt => HotkeyModifier::ControlOrAlt,
            modifier::HotkeyModifier::Shift => HotkeyModifier::Shift,
        }
    }
}

impl<'record> From<SystemHotkeyTranslation<'record>> for SystemHotkeyRecord<'record> {
    fn from(translation: SystemHotkeyTranslation<'record>) -> Self {
        let system_hotkey::SystemHotkeyRecord {
            section,
            comment,
            default_key_code,
            default_modifier,
            class,
        } = translation.system_hotkey;
        Self {
            section,
            comment: comment.clone(),
            default_key_code: *default_key_code,
            default_modifier: SystemHotkeyTranslation::translate_modifier(*default_modifier),
            class: SystemHotkeyTranslation::translate_class(*class),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_has_its_counterpart() {
        let classes = [
            class::SystemHotkeyClass::Menu,
            class::SystemHotkeyClass::ControlGroup,
            class::SystemHotkeyClass::Game,
            class::SystemHotkeyClass::Camera,
            class::SystemHotkeyClass::Observer,
            class::SystemHotkeyClass::Replay,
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
            modifier::HotkeyModifier::Absence,
            modifier::HotkeyModifier::Alt,
            modifier::HotkeyModifier::Control,
            modifier::HotkeyModifier::ControlOrAlt,
            modifier::HotkeyModifier::Shift,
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
}
