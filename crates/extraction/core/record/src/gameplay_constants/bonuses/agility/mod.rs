use crate::quantity::Multiplier;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct AgilityBonuses {
    pub defense_bonus: Multiplier,
    pub attack_speed_bonus: Multiplier,
}

impl Layer for AgilityBonuses {
    type Layer = DomainLayer;
}

impl ValueObject for AgilityBonuses {}
