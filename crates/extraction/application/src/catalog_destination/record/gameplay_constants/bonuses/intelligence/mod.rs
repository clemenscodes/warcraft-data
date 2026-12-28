use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::gameplay_constants::bonuses;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct IntelligenceBonuses {
    pub mana_bonus: u32,
    pub regeneration_bonus: u32,
}

impl Layer for IntelligenceBonuses {
    type Layer = ApplicationLayer;
}

impl From<bonuses::IntelligenceBonuses> for IntelligenceBonuses {
    fn from(record: bonuses::IntelligenceBonuses) -> Self {
        let bonuses::IntelligenceBonuses {
            mana_bonus,
            regeneration_bonus,
        } = record;
        Self {
            mana_bonus,
            regeneration_bonus: regeneration_bonus.thousandth_count(),
        }
    }
}
