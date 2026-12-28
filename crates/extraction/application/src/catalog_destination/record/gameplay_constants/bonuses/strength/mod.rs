use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::gameplay_constants::bonuses;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct StrengthBonuses {
    pub attack_bonus: u32,
    pub hit_point_bonus: u32,
    pub regeneration_bonus: u32,
}

impl Layer for StrengthBonuses {
    type Layer = ApplicationLayer;
}

impl From<bonuses::StrengthBonuses> for StrengthBonuses {
    fn from(record: bonuses::StrengthBonuses) -> Self {
        let bonuses::StrengthBonuses {
            attack_bonus,
            hit_point_bonus,
            regeneration_bonus,
        } = record;
        Self {
            attack_bonus: attack_bonus.thousandth_count(),
            hit_point_bonus,
            regeneration_bonus: regeneration_bonus.thousandth_count(),
        }
    }
}
