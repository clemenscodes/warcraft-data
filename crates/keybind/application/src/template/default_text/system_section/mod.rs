use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use keybind_core_system_hotkey::SystemHotkey;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(super) struct SystemSection<'catalog> {
    system_hotkey: &'catalog SystemHotkey,
}

impl Layer for SystemSection<'_> {
    type Layer = ApplicationLayer;
}

impl<'catalog> From<&'catalog SystemHotkey> for SystemSection<'catalog> {
    fn from(system_hotkey: &'catalog SystemHotkey) -> Self {
        Self { system_hotkey }
    }
}

impl fmt::Display for SystemSection<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let section = self.system_hotkey.section().text();
        let key_code = self.system_hotkey.default_key_code();
        let class_line = self.system_hotkey.class().file_line();
        let modifier = self.system_hotkey.default_modifier().maybe_file_text();
        let modifier_line = modifier.map(|modifier| format!("Modifier={modifier}\n"));
        let modifier_line = modifier_line.unwrap_or_default();
        write!(
            formatter,
            "[{section}]\nHotkey={key_code}\n{class_line}\n{modifier_line}\n"
        )
    }
}
