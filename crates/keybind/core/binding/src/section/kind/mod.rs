use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_system_hotkey::SystemHotkeyClass;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum SectionKind {
    #[default]
    Ability,
    Command,
    System {
        class: SystemHotkeyClass,
    },
}

impl Layer for SectionKind {
    type Layer = DomainLayer;
}

impl ValueObject for SectionKind {}
