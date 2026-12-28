mod attribute;

use crate::unit::PrimaryAttribute;
pub use attribute::AttributeStatistic;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct HeroStatistics {
    hero: warcraft_core_statistics::HeroStatistics,
}

impl Layer for HeroStatistics {
    type Layer = ApplicationLayer;
}

impl ReadModel for HeroStatistics {}

impl HeroStatistics {
    pub fn strength(&self) -> AttributeStatistic {
        AttributeStatistic::from(self.hero.strength())
    }

    pub fn agility(&self) -> AttributeStatistic {
        AttributeStatistic::from(self.hero.agility())
    }

    pub fn intelligence(&self) -> AttributeStatistic {
        AttributeStatistic::from(self.hero.intelligence())
    }

    pub fn primary_attribute(&self) -> PrimaryAttribute {
        PrimaryAttribute::from(self.hero.primary_attribute())
    }

    pub fn primary_statistic(&self) -> AttributeStatistic {
        AttributeStatistic::from(self.hero.primary_statistic())
    }
}

impl From<warcraft_core_statistics::HeroStatistics> for HeroStatistics {
    fn from(hero: warcraft_core_statistics::HeroStatistics) -> Self {
        Self { hero }
    }
}
