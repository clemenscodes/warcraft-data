use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use warcraft_core_hotkey::SystemHotkeyClass;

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
