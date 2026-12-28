#![no_std]

extern crate alloc;

pub mod ability;
pub mod command;
mod entry;
pub mod section;
mod system;

use ability::AbilityBinding;
use alloc::boxed::Box;
use command::CommandBinding;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use entry::BindingEntry;
use section::{Section, SectionKind};
pub use system::SystemBinding;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Binding {
    Ability {
        ability_binding: Box<AbilityBinding>,
    },
    Command {
        command_binding: CommandBinding,
    },
    System {
        system_binding: SystemBinding,
    },
}

impl Layer for Binding {
    type Layer = DomainLayer;
}

impl ValueObject for Binding {}

impl Binding {
    pub fn maybe_ability_binding(&self) -> Option<&AbilityBinding> {
        match self {
            Self::Ability { ability_binding } => Some(ability_binding),
            Self::Command { .. } | Self::System { .. } => None,
        }
    }

    pub fn maybe_command_binding(&self) -> Option<&CommandBinding> {
        match self {
            Self::Command { command_binding } => Some(command_binding),
            Self::Ability { .. } | Self::System { .. } => None,
        }
    }

    pub fn maybe_system_binding(&self) -> Option<&SystemBinding> {
        match self {
            Self::System { system_binding } => Some(system_binding),
            Self::Ability { .. } | Self::Command { .. } => None,
        }
    }

    pub fn overlay_base(self, base: Option<Self>) -> Self {
        match self {
            Self::Ability { ability_binding } => match base {
                Some(Self::Ability {
                    ability_binding: base_binding,
                }) => Self::from(ability_binding.overlay_base(*base_binding)),
                Some(Self::System { system_binding }) => Self::from(system_binding),
                Some(Self::Command { .. }) | None => {
                    let base_binding = Box::<AbilityBinding>::default();
                    Self::from(ability_binding.overlay_base(*base_binding))
                }
            },
            Self::Command { command_binding } => {
                let base_binding = match base {
                    Some(Self::Command { command_binding }) => command_binding,
                    Some(Self::Ability { .. } | Self::System { .. }) | None => {
                        CommandBinding::default()
                    }
                };
                Self::from(command_binding.overlay_base(base_binding))
            }
            Self::System { system_binding } => Self::from(system_binding),
        }
    }
}

impl From<AbilityBinding> for Binding {
    fn from(ability_binding: AbilityBinding) -> Self {
        let ability_binding = Box::new(ability_binding);
        Self::Ability { ability_binding }
    }
}

impl From<CommandBinding> for Binding {
    fn from(command_binding: CommandBinding) -> Self {
        Self::Command { command_binding }
    }
}

impl From<SystemBinding> for Binding {
    fn from(system_binding: SystemBinding) -> Self {
        Self::System { system_binding }
    }
}

impl From<&Section<'_>> for Binding {
    fn from(section: &Section<'_>) -> Self {
        match section.section_kind() {
            SectionKind::Ability => Self::from(AbilityBinding::from(section)),
            SectionKind::Command => Self::from(CommandBinding::from(section)),
            SectionKind::System { class } => Self::from(SystemBinding::from((section, class))),
        }
    }
}

impl fmt::Display for Binding {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ability { ability_binding } => write!(formatter, "{ability_binding}"),
            Self::Command { command_binding } => write!(formatter, "{command_binding}"),
            Self::System { system_binding } => write!(formatter, "{system_binding}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;
    use alloc::vec::Vec;
    use keybind_core_hotkey::{ButtonRole, Hotkey};
    use keybind_core_system_hotkey::SystemHotkeyClass;

    mod fixture {
        use crate::ability::{AbilityBinding, ButtonBinding};
        use crate::command::CommandBinding;
        use crate::section::field::SectionField;
        use crate::section::{Section, SectionKind};
        use crate::{Binding, SystemBinding};
        use keybind_core_hotkey::{ButtonRole, Hotkey};
        use keybind_core_system_hotkey::SystemHotkeyClass;

        pub fn hotkey_factory(text: &str) -> Hotkey {
            text.parse().unwrap()
        }

        pub fn ability_factory(text: &str) -> Binding {
            let button = ButtonBinding::default().set_hotkey(Some(hotkey_factory(text)));
            Binding::from(AbilityBinding::default().set_button(ButtonRole::OnButton, button))
        }

        pub fn command_factory(text: &str) -> Binding {
            let hotkey = hotkey_factory(text);
            Binding::from(CommandBinding::default().set_hotkey(Some(hotkey)))
        }

        pub fn system_factory(text: &str) -> Binding {
            let hotkey = hotkey_factory(text);
            Binding::from(SystemBinding::from((hotkey, SystemHotkeyClass::Game, None)))
        }

        pub fn section_factory(section_kind: SectionKind) -> Section<'static> {
            let line = "Hotkey=Q";
            let section_field = SectionField::try_from(line).unwrap();
            Section::from(section_kind).add_field(section_field)
        }
    }

    #[test]
    fn the_kind_of_a_section_decides_the_binding_it_makes() {
        let class = SystemHotkeyClass::Game;
        let section_kinds = [
            SectionKind::Ability,
            SectionKind::Command,
            SectionKind::System { class },
        ];

        let bindings = section_kinds
            .map(|section_kind| Binding::from(&fixture::section_factory(section_kind)));

        let expectation = [
            fixture::ability_factory("Q"),
            fixture::command_factory("Q"),
            fixture::system_factory("Q"),
        ];
        assert_eq!(bindings, expectation);
    }

    #[test]
    fn a_binding_is_the_binding_of_a_single_kind() {
        let bindings = [
            fixture::ability_factory("Q"),
            fixture::command_factory("Q"),
            fixture::system_factory("Q"),
        ];

        let ability_bindings = bindings
            .each_ref()
            .map(|binding| binding.maybe_ability_binding().is_some());

        let command_bindings = bindings
            .each_ref()
            .map(|binding| binding.maybe_command_binding().is_some());
        let system_bindings = bindings
            .each_ref()
            .map(|binding| binding.maybe_system_binding().is_some());
        assert_eq!(ability_bindings, [true, false, false]);
        assert_eq!(command_bindings, [false, true, false]);
        assert_eq!(system_bindings, [false, false, true]);
    }

    #[test]
    fn a_binding_reads_as_the_lines_of_its_fields() {
        let bindings = [
            fixture::ability_factory("Q"),
            fixture::command_factory("W"),
            fixture::system_factory("9"),
        ];

        let texts = bindings.map(|binding| binding.to_string());

        let expectation = ["Hotkey=Q\n", "Hotkey=W\n", "Hotkey=9\nGameCommand=1\n"];
        assert_eq!(texts, expectation);
    }

    #[test]
    fn an_overlay_replaces_the_values_of_a_base_of_its_kind() {
        let overlays = [
            fixture::ability_factory("W"),
            fixture::command_factory("W"),
            fixture::system_factory("W"),
        ];
        let bases = [
            fixture::ability_factory("Q"),
            fixture::command_factory("Q"),
            fixture::system_factory("Q"),
        ];

        let bindings = overlays
            .iter()
            .zip(bases)
            .map(|(overlay, base)| overlay.clone().overlay_base(Some(base)));

        assert_eq!(Vec::from_iter(bindings), overlays);
    }

    #[test]
    fn an_overlay_without_a_base_is_the_binding_itself() {
        let overlays = [
            fixture::ability_factory("W"),
            fixture::command_factory("W"),
            fixture::system_factory("W"),
        ];

        let bindings = overlays
            .each_ref()
            .map(|overlay| overlay.clone().overlay_base(None));

        assert_eq!(bindings, overlays);
    }

    #[test]
    fn a_system_binding_stays_below_the_overlay_of_an_ability() {
        let base = fixture::system_factory("9");
        let overlay = fixture::ability_factory("W");

        let binding = overlay.overlay_base(Some(base.clone()));

        assert_eq!(binding, base);
    }

    #[test]
    fn an_overlay_replaces_a_base_of_any_kind_but_a_system_binding_below_an_ability() {
        let ability = fixture::ability_factory("Q");
        let command = fixture::command_factory("W");
        let system = fixture::system_factory("9");

        let bindings = [
            ability.clone().overlay_base(Some(command.clone())),
            command.clone().overlay_base(Some(ability.clone())),
            command.clone().overlay_base(Some(system)),
        ];

        assert_eq!(bindings, [ability, command.clone(), command]);
    }

    #[test]
    fn the_button_of_an_ability_is_reached_through_its_binding() {
        let binding = fixture::ability_factory("Q");

        let ability_binding = binding.maybe_ability_binding().unwrap();

        let button = ability_binding.select_button(ButtonRole::OnButton);
        let hotkey: Hotkey = fixture::hotkey_factory("Q");
        assert_eq!(button.maybe_hotkey(), Some(hotkey));
    }
}
