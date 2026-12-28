use crate::effectiveness::DamageEffectiveness;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct DamageMatrixBlueprint {
    pub normal_attack: DamageEffectiveness,
    pub pierce_attack: DamageEffectiveness,
    pub siege_attack: DamageEffectiveness,
    pub magic_attack: DamageEffectiveness,
    pub chaos_attack: DamageEffectiveness,
    pub spell_attack: DamageEffectiveness,
    pub hero_attack: DamageEffectiveness,
}

impl Layer for DamageMatrixBlueprint {
    type Layer = DomainLayer;
}

impl ValueObject for DamageMatrixBlueprint {}
