use crate::evasion::Evasion;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use warcraft_core_balance::GameplayConstants;
use warcraft_core_unit::{HeroAttributes, UnitCombat};

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct UnitStatisticsBlueprint {
    pub combat: UnitCombat,
    pub hero_attributes: Option<HeroAttributes>,
    pub hero_level: u32,
    pub evasion: Evasion,
    pub gameplay_constants: GameplayConstants,
}

impl Layer for UnitStatisticsBlueprint {
    type Layer = DomainLayer;
}
