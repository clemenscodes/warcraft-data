use crate::balance::GameplayConstants;
use crate::statistics::evasion::Evasion;
use crate::unit::{HeroAttributes, UnitCombat};
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct UnitStatisticsBlueprint {
    pub combat: UnitCombat,
    pub hero_attributes: Option<HeroAttributes>,
    pub hero_level: u32,
    pub evasion: Evasion,
    pub gameplay_constants: GameplayConstants,
}

impl Layer for UnitStatisticsBlueprint {
    type Layer = ApplicationLayer;
}
