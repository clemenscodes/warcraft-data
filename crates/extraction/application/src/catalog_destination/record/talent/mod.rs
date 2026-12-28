use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::talent;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct TalentRecord {
    pub talent: String,
    pub base_ability: String,
}

impl Layer for TalentRecord {
    type Layer = ApplicationLayer;
}

impl From<talent::TalentRecord> for TalentRecord {
    fn from(record: talent::TalentRecord) -> Self {
        let talent::TalentRecord {
            talent,
            base_ability,
        } = record;
        Self {
            talent: String::from(talent),
            base_ability: String::from(base_ability),
        }
    }
}
