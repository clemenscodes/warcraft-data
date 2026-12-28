use crate::bonus::{AgilityBonuses, IntelligenceBonuses, StrengthBonuses};
use crate::matrix::DamageMatrix;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct GameplayConstantsBlueprint {
    pub strength_bonuses: StrengthBonuses,
    pub intelligence_bonuses: IntelligenceBonuses,
    pub agility_bonuses: AgilityBonuses,
    pub maximum_hero_level: u32,
    pub damage_matrix: DamageMatrix,
}

impl Layer for GameplayConstantsBlueprint {
    type Layer = DomainLayer;
}

impl ValueObject for GameplayConstantsBlueprint {}
