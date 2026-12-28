use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::gameplay_constants::bonuses;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct AgilityBonuses {
    pub defense_bonus: u32,
    pub attack_speed_bonus: u32,
}

impl Layer for AgilityBonuses {
    type Layer = ApplicationLayer;
}

impl From<bonuses::AgilityBonuses> for AgilityBonuses {
    fn from(record: bonuses::AgilityBonuses) -> Self {
        let bonuses::AgilityBonuses {
            defense_bonus,
            attack_speed_bonus,
        } = record;
        Self {
            defense_bonus: defense_bonus.thousandth_count(),
            attack_speed_bonus: attack_speed_bonus.thousandth_count(),
        }
    }
}
