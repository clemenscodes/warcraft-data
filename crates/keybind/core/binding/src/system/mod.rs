use crate::section::Section;
use crate::section::field::key::FieldKey;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_hotkey::{Hotkey, VirtualKey};
use keybind_core_system_hotkey::{HotkeyModifier, SystemHotkeyClass};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct SystemBinding {
    hotkey: Hotkey,
    class: SystemHotkeyClass,
    modifier: Option<HotkeyModifier>,
}

impl Layer for SystemBinding {
    type Layer = DomainLayer;
}

impl ValueObject for SystemBinding {}

impl SystemBinding {
    pub fn hotkey(&self) -> Hotkey {
        self.hotkey
    }

    pub fn class(&self) -> SystemHotkeyClass {
        self.class
    }

    pub fn maybe_modifier(&self) -> Option<HotkeyModifier> {
        self.modifier
    }

    pub fn set_hotkey(self, hotkey: Hotkey) -> Self {
        Self { hotkey, ..self }
    }
}

impl From<(Hotkey, SystemHotkeyClass, Option<HotkeyModifier>)> for SystemBinding {
    fn from(
        (hotkey, class, modifier): (Hotkey, SystemHotkeyClass, Option<HotkeyModifier>),
    ) -> Self {
        Self {
            hotkey,
            class,
            modifier,
        }
    }
}

impl From<(&Section<'_>, SystemHotkeyClass)> for SystemBinding {
    fn from((section, class): (&Section<'_>, SystemHotkeyClass)) -> Self {
        let default_hotkey = Hotkey::from(VirtualKey::default());
        let hotkey = section
            .maybe_value(FieldKey::Hotkey)
            .unwrap_or(default_hotkey);
        let modifier = section
            .texts(FieldKey::Modifier)
            .flat_map(HotkeyModifier::try_from)
            .next();
        Self {
            hotkey,
            class,
            modifier,
        }
    }
}

impl fmt::Display for SystemBinding {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let hotkey_line = FieldKey::Hotkey.compose_line(Some(self.hotkey));
        let class_line = self.class.file_line();
        let modifier_text = self
            .modifier
            .and_then(|modifier| modifier.maybe_file_text());
        let modifier_line = FieldKey::Modifier.compose_line(modifier_text);
        write!(formatter, "{hotkey_line}{class_line}\n{modifier_line}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::section::SectionKind;
    use crate::section::field::SectionField;
    use alloc::format;
    use alloc::string::ToString;

    mod fixture {
        use super::{Section, SectionField, SectionKind, SystemBinding, SystemHotkeyClass};

        pub fn system_factory(text: &str) -> SystemBinding {
            let class = SystemHotkeyClass::ControlGroup;
            let section_fields = text
                .lines()
                .map(|line| SectionField::try_from(line).unwrap());
            let section = section_fields.fold(
                Section::from(SectionKind::System { class }),
                Section::add_field,
            );
            SystemBinding::from((&section, class))
        }
    }

    #[test]
    fn a_section_makes_the_binding_with_its_hotkey_and_its_modifier() {
        let text = "Hotkey=49\nModifier=Ctrl";

        let system_binding = fixture::system_factory(text);

        let hotkey = Hotkey::from(VirtualKey::from(49));
        assert_eq!(system_binding.hotkey(), hotkey);
        assert_eq!(system_binding.class(), SystemHotkeyClass::ControlGroup);
        assert_eq!(
            system_binding.maybe_modifier(),
            Some(HotkeyModifier::Control)
        );
        assert_eq!(
            system_binding.to_string(),
            "Hotkey=49\nCtrlGroupCommand=1\nModifier=Ctrl\n"
        );
    }

    #[test]
    fn a_section_without_a_hotkey_makes_the_hotkey_of_the_code_zero() {
        let text = "";

        let system_binding = fixture::system_factory(text);

        assert_eq!(system_binding.maybe_modifier(), None);
        assert_eq!(system_binding.to_string(), "Hotkey=0\nCtrlGroupCommand=1\n");
    }

    #[test]
    fn every_modifier_of_a_section_is_the_modifier_of_its_binding() {
        let texts = ["Alt", "Ctrl", "Ctrl_or_Alt", "Shift"];

        let system_bindings = texts
            .map(|text| fixture::system_factory(&format!("Modifier={text}")));

        let expectation = [
            HotkeyModifier::Alt,
            HotkeyModifier::Control,
            HotkeyModifier::ControlOrAlt,
            HotkeyModifier::Shift,
        ];
        assert_eq!(
            system_bindings.map(|system_binding| system_binding.maybe_modifier()),
            expectation.map(Some)
        );
    }

    #[test]
    fn a_binding_with_the_absence_of_a_modifier_has_no_line_for_it() {
        let hotkey = Hotkey::from(VirtualKey::from(9));
        let modifier = Some(HotkeyModifier::Absence);

        let system_binding = SystemBinding::from((hotkey, SystemHotkeyClass::Game, modifier));

        assert_eq!(system_binding.to_string(), "Hotkey=9\nGameCommand=1\n");
    }

    #[test]
    fn a_new_hotkey_replaces_the_hotkey_alone() {
        let system_binding = fixture::system_factory("Hotkey=49\nModifier=Ctrl");
        let hotkey = Hotkey::from(VirtualKey::from(65));

        let system_binding = system_binding.set_hotkey(hotkey);

        assert_eq!(
            system_binding.to_string(),
            "Hotkey=65\nCtrlGroupCommand=1\nModifier=Ctrl\n"
        );
    }
}
