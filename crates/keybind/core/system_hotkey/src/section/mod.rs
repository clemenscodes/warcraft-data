mod blueprint;

pub use blueprint::SectionHotkeysBlueprint;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SectionHotkeys {
    blueprint: SectionHotkeysBlueprint,
}

impl Layer for SectionHotkeys {
    type Layer = DomainLayer;
}

impl ValueObject for SectionHotkeys {}

impl From<SectionHotkeysBlueprint> for SectionHotkeys {
    fn from(blueprint: SectionHotkeysBlueprint) -> Self {
        Self { blueprint }
    }
}

impl SectionHotkeys {
    pub fn section(&self) -> &str {
        &self.blueprint.section
    }

    pub fn maybe_hotkey(&self) -> Option<&str> {
        self.blueprint.hotkey.as_deref()
    }

    pub fn maybe_off_hotkey(&self) -> Option<&str> {
        self.blueprint.off_hotkey.as_deref()
    }

    pub fn maybe_research_hotkey(&self) -> Option<&str> {
        self.blueprint.research_hotkey.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;

    #[test]
    fn the_hotkeys_of_a_section_contain_every_value_of_their_blueprint() {
        let blueprint = SectionHotkeysBlueprint {
            section: String::from("Adef"),
            hotkey: Some(String::from("D")),
            off_hotkey: Some(String::from("")),
            research_hotkey: Some(String::from("E")),
        };

        let section_hotkeys = SectionHotkeys::from(blueprint);

        assert_eq!(section_hotkeys.section(), "Adef");
        assert_eq!(section_hotkeys.maybe_hotkey(), Some("D"));
        assert_eq!(section_hotkeys.maybe_off_hotkey(), Some(""));
        assert_eq!(section_hotkeys.maybe_research_hotkey(), Some("E"));
    }

    #[test]
    fn a_section_without_a_hotkey_has_none() {
        let section_hotkeys = SectionHotkeys::default();

        let hotkey = section_hotkeys.maybe_hotkey();

        assert_eq!(hotkey, None);
    }
}
