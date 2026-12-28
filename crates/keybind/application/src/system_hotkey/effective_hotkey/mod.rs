use crate::custom_keys::CustomKeys;
use crate::key::KeyCode;
use crate::system_hotkey::hotkey::SystemHotkey;
use crate::system_hotkey::modifier::HotkeyModifier;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use keybind_core_binding::SystemBinding;
use keybind_core_hotkey::Hotkey;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct EffectiveHotkey {
    key_code: KeyCode,
    modifier: HotkeyModifier,
}

impl Layer for EffectiveHotkey {
    type Layer = ApplicationLayer;
}

impl From<(KeyCode, HotkeyModifier)> for EffectiveHotkey {
    fn from((key_code, modifier): (KeyCode, HotkeyModifier)) -> Self {
        Self { key_code, modifier }
    }
}

impl From<(&SystemHotkey, &CustomKeys)> for EffectiveHotkey {
    fn from((system_hotkey, custom_keys): (&SystemHotkey, &CustomKeys)) -> Self {
        let system_binding = custom_keys
            .content()
            .maybe_system_binding(system_hotkey.section().into());
        let file_code = match system_binding.map(SystemBinding::hotkey) {
            Some(Hotkey::VirtualKey { virtual_key }) => Some(virtual_key.code()),
            Some(
                Hotkey::Letter { .. } | Hotkey::FunctionKey { .. } | Hotkey::LevelTokens { .. },
            )
            | None => None,
        };
        let codes = file_code
            .into_iter()
            .chain([system_hotkey.default_key_code()]);
        let mut key_codes = codes.flat_map(KeyCode::try_from);
        let key_code = key_codes.next().unwrap_or(KeyCode::EscapeKey);
        Self::from((key_code, system_hotkey.default_modifier()))
    }
}

impl EffectiveHotkey {
    pub fn key_code(&self) -> KeyCode {
        self.key_code
    }

    pub fn modifier(&self) -> HotkeyModifier {
        self.modifier
    }
}

impl fmt::Display for EffectiveHotkey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}{}", self.modifier, self.key_code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use keybind_core_binding::Binding;
    use keybind_core_identity::ObjectIdentity;
    use keybind_core_system_hotkey::{SystemHotkeyBlueprint, SystemHotkeyClass};

    mod helper {
        use super::*;

        pub(super) fn text_factory(default_key_code: u32, hotkey_text: &str) -> String {
            let section = ObjectIdentity::new("itm1");
            let class = SystemHotkeyClass::Game;
            let system_hotkey = SystemHotkey::from(keybind_core_system_hotkey::SystemHotkey::from(
                SystemHotkeyBlueprint {
                    section,
                    comment: String::from("Item 1"),
                    default_key_code,
                    default_modifier: keybind_core_system_hotkey::HotkeyModifier::Control,
                    class,
                },
            ));
            let hotkey: Hotkey = hotkey_text.parse().unwrap();
            let system_binding = SystemBinding::from((hotkey, class, None));
            let custom_keys = keybind_core_custom_keys::CustomKeys::default()
                .insert_binding(section, Binding::from(system_binding));
            let custom_keys = CustomKeys::from(custom_keys);
            EffectiveHotkey::from((&system_hotkey, &custom_keys)).to_string()
        }
    }

    #[test]
    fn a_virtual_key_of_the_file_replaces_the_default() {
        let default_code = u32::from(KeyCode::EscapeKey);

        let text = helper::text_factory(default_code, "51");

        assert_eq!(text, "Ctrl + 3");
    }

    #[test]
    fn a_hotkey_that_is_no_virtual_key_leaves_the_default() {
        let hotkey_texts = ["Q", "F5", "Q,W"];

        let texts = hotkey_texts.map(|hotkey_text| helper::text_factory(51, hotkey_text));

        assert_eq!(texts, ["Ctrl + 3"; 3]);
    }

    #[test]
    fn a_default_that_is_no_key_is_the_escape_key() {
        let hotkey_text = "Q";

        let text = helper::text_factory(u32::MAX, hotkey_text);

        assert_eq!(text, "Ctrl + Esc");
    }
}
