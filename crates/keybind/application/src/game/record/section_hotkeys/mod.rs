use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use keybind_core_system_hotkey::{SectionHotkeys, SectionHotkeysBlueprint};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SectionHotkeysRecord {
    pub section: String,
    pub hotkey: Option<String>,
    pub off_hotkey: Option<String>,
    pub research_hotkey: Option<String>,
}

impl Layer for SectionHotkeysRecord {
    type Layer = ApplicationLayer;
}

impl From<SectionHotkeysRecord> for SectionHotkeys {
    fn from(section_record: SectionHotkeysRecord) -> Self {
        let SectionHotkeysRecord {
            section,
            hotkey,
            off_hotkey,
            research_hotkey,
        } = section_record;
        Self::from(SectionHotkeysBlueprint {
            section,
            hotkey,
            off_hotkey,
            research_hotkey,
        })
    }
}
