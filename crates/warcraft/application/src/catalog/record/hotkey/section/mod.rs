use domain_driven_design_application::layer::{ApplicationLayer, Layer};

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
