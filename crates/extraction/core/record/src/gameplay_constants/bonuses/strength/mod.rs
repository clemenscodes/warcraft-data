use crate::quantity::Multiplier;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct StrengthBonuses {
    pub attack_bonus: Multiplier,
    pub hit_point_bonus: u32,
    pub regeneration_bonus: Multiplier,
}

impl Layer for StrengthBonuses {
    type Layer = DomainLayer;
}

impl ValueObject for StrengthBonuses {}
