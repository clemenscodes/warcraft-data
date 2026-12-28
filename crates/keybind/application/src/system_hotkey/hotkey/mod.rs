use crate::identity::ObjectIdentity;
use crate::system_hotkey::class::SystemHotkeyClass;
use crate::system_hotkey::context::HotkeyContext;
use crate::system_hotkey::modifier::HotkeyModifier;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SystemHotkey {
    content: keybind_core_system_hotkey::SystemHotkey,
}

impl Layer for SystemHotkey {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_system_hotkey::SystemHotkey> for SystemHotkey {
    fn from(content: keybind_core_system_hotkey::SystemHotkey) -> Self {
        Self { content }
    }
}

impl SystemHotkey {
    pub fn section(&self) -> ObjectIdentity {
        ObjectIdentity::from(self.content.section())
    }

    pub fn comment(&self) -> &str {
        self.content.comment()
    }

    pub fn default_key_code(&self) -> u32 {
        self.content.default_key_code()
    }

    pub fn default_modifier(&self) -> HotkeyModifier {
        HotkeyModifier::from(self.content.default_modifier())
    }

    pub fn class(&self) -> SystemHotkeyClass {
        SystemHotkeyClass::from(self.content.class())
    }

    pub fn resolve_context(&self) -> HotkeyContext {
        HotkeyContext::from(self.content.resolve_context())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) mod fixture {
        use super::*;
        use keybind_core_system_hotkey::SystemHotkeyBlueprint;

        pub(crate) fn system_hotkey_factory(
            section: &'static str,
            class: SystemHotkeyClass,
        ) -> SystemHotkey {
            SystemHotkey::from(keybind_core_system_hotkey::SystemHotkey::from(
                SystemHotkeyBlueprint {
                    section: keybind_core_identity::ObjectIdentity::new(section),
                    comment: String::from("Comment"),
                    default_key_code: 49,
                    default_modifier: keybind_core_system_hotkey::HotkeyModifier::Alt,
                    class: keybind_core_system_hotkey::SystemHotkeyClass::from(class),
                },
            ))
        }
    }

    #[test]
    fn a_system_hotkey_has_its_defaults_and_the_context_of_its_section() {
        let class = SystemHotkeyClass::Observer;

        let system_hotkey = fixture::system_hotkey_factory("TMap", class);

        assert_eq!(system_hotkey.section(), ObjectIdentity::new("TMap"));
        assert_eq!(system_hotkey.comment(), "Comment");
        assert_eq!(system_hotkey.default_key_code(), 49);
        assert_eq!(system_hotkey.default_modifier(), HotkeyModifier::Alt);
        assert_eq!(system_hotkey.class(), class);
        assert_eq!(system_hotkey.resolve_context(), HotkeyContext::Observer);
    }
}
