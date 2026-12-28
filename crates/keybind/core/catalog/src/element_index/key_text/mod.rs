use core::cmp::Ordering;
use domain_driven_design_application::entity::Entity;
use keybind_core_ability::TalentVariant;
use keybind_core_object::Object;
use keybind_core_system_hotkey::{SectionHotkeys, SystemHotkey};

pub(crate) trait KeyText {
    fn key_text(&self) -> &str;

    fn compare_text(&self, text: &str) -> Ordering {
        let key_bytes = self
            .key_text()
            .bytes()
            .map(|byte| byte.to_ascii_lowercase());
        let text_bytes = text.bytes().map(|byte| byte.to_ascii_lowercase());
        key_bytes.cmp(text_bytes)
    }
}

impl KeyText for Object {
    fn key_text(&self) -> &str {
        self.identity().text()
    }
}

impl KeyText for SectionHotkeys {
    fn key_text(&self) -> &str {
        self.section()
    }
}

impl KeyText for SystemHotkey {
    fn key_text(&self) -> &str {
        self.section().text()
    }
}

impl KeyText for TalentVariant {
    fn key_text(&self) -> &str {
        self.talent().text()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;
    use keybind_core_system_hotkey::SectionHotkeysBlueprint;

    #[test]
    fn a_key_compares_with_a_text_without_regard_to_its_case() {
        let section_hotkeys = SectionHotkeys::from(SectionHotkeysBlueprint {
            section: String::from("Hpal"),
            ..SectionHotkeysBlueprint::default()
        });

        let ranks = ["hPAL", "HTOW", "AHhb"].map(|text| section_hotkeys.compare_text(text));

        assert_eq!(ranks, [Ordering::Equal, Ordering::Less, Ordering::Greater]);
    }
}
