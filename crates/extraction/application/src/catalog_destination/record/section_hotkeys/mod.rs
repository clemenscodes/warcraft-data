use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::section_hotkeys;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SectionHotkeys {
    pub section: String,
    pub hotkey: Option<String>,
    pub off_hotkey: Option<String>,
    pub research_hotkey: Option<String>,
}

impl Layer for SectionHotkeys {
    type Layer = ApplicationLayer;
}

impl From<section_hotkeys::SectionHotkeys> for SectionHotkeys {
    fn from(record: section_hotkeys::SectionHotkeys) -> Self {
        let section_hotkeys::SectionHotkeys {
            section,
            hotkey,
            off_hotkey,
            research_hotkey,
        } = record;
        Self {
            section,
            hotkey,
            off_hotkey,
            research_hotkey,
        }
    }
}
