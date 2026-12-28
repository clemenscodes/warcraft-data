use crate::quantity::Multiplier;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct DamageEffectiveness {
    pub multipliers: [Multiplier; 8],
}

impl Layer for DamageEffectiveness {
    type Layer = DomainLayer;
}

impl ValueObject for DamageEffectiveness {}
