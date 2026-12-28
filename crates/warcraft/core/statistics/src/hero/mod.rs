mod attribute;
mod bonuses;

pub use attribute::AttributeStatistic;
pub use bonuses::HeroBonuses;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use warcraft_core_unit::{HeroAttributes, PrimaryAttribute};

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct HeroStatistics {
    strength: AttributeStatistic,
    agility: AttributeStatistic,
    intelligence: AttributeStatistic,
    primary_attribute: PrimaryAttribute,
}

impl Layer for HeroStatistics {
    type Layer = DomainLayer;
}

impl HeroStatistics {
    pub fn strength(&self) -> AttributeStatistic {
        self.strength
    }

    pub fn agility(&self) -> AttributeStatistic {
        self.agility
    }

    pub fn intelligence(&self) -> AttributeStatistic {
        self.intelligence
    }

    pub fn primary_attribute(&self) -> PrimaryAttribute {
        self.primary_attribute
    }

    pub fn primary_statistic(&self) -> AttributeStatistic {
        match self.primary_attribute {
            PrimaryAttribute::Strength => self.strength,
            PrimaryAttribute::Agility => self.agility,
            PrimaryAttribute::Intelligence => self.intelligence,
        }
    }
}

impl From<(HeroAttributes, u32)> for HeroStatistics {
    fn from((hero_attributes, hero_level): (HeroAttributes, u32)) -> Self {
        let base = hero_attributes.base();
        let growth = hero_attributes.growth();
        let strength = AttributeStatistic::from((base.strength(), growth.strength(), hero_level));
        let agility = AttributeStatistic::from((base.agility(), growth.agility(), hero_level));
        let intelligence = AttributeStatistic::from((
            base.intelligence(),
            growth.intelligence(),
            hero_level,
        ));
        let primary_attribute = hero_attributes.primary_attribute();
        Self {
            strength,
            agility,
            intelligence,
            primary_attribute,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use warcraft_core_quantity::GrowthRate;
    use warcraft_core_unit::{AttributeBase, AttributeGrowth, ManaPool};

    #[test]
    fn every_attribute_of_a_hero_grows_by_its_own_rate() {
        let base = AttributeBase::from((23, 11, 17));
        let [strength, agility, intelligence] = [3000, 1500, 1000].map(GrowthRate::from);
        let growth = AttributeGrowth::from((strength, agility, intelligence));
        let mana_pool = ManaPool::default();
        let hero_attributes = HeroAttributes::from((
            mana_pool,
            base,
            growth,
            PrimaryAttribute::Agility,
        ));

        let hero = HeroStatistics::from((hero_attributes, 3));

        assert_eq!(hero.strength().point_count(), 29);
        assert_eq!(hero.agility().point_count(), 14);
        assert_eq!(hero.intelligence().point_count(), 19);
        assert_eq!(hero.primary_attribute(), PrimaryAttribute::Agility);
    }

    #[test]
    fn the_primary_attribute_decides_the_primary_statistic() {
        let base = AttributeBase::from((23, 11, 17));
        let statistics = [
            PrimaryAttribute::Strength,
            PrimaryAttribute::Agility,
            PrimaryAttribute::Intelligence,
        ]
        .map(|primary_attribute| {
            let growth = AttributeGrowth::default();
            let mana_pool = ManaPool::default();
            let hero_attributes = HeroAttributes::from((
                mana_pool,
                base,
                growth,
                primary_attribute,
            ));
            HeroStatistics::from((hero_attributes, 1))
        });

        let point_counts = statistics.map(|hero| hero.primary_statistic().point_count());

        assert_eq!(point_counts, [23, 11, 17]);
    }
}
