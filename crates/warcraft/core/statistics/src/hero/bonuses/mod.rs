use super::HeroStatistics;
use crate::count_figure::CountFigure;
use crate::floor_count::FloorCount;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use warcraft_core_balance::GameplayConstants;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct HeroBonuses {
    hit_point_count: u32,
    hit_point_regeneration: f32,
    mana_point_count: u32,
    mana_regeneration: f32,
    armor: f32,
    damage: u32,
}

impl Layer for HeroBonuses {
    type Layer = DomainLayer;
}

impl HeroBonuses {
    pub fn hit_point_count(&self) -> u32 {
        self.hit_point_count
    }

    pub fn hit_point_regeneration(&self) -> f32 {
        self.hit_point_regeneration
    }

    pub fn mana_point_count(&self) -> u32 {
        self.mana_point_count
    }

    pub fn mana_regeneration(&self) -> f32 {
        self.mana_regeneration
    }

    pub fn armor(&self) -> f32 {
        self.armor
    }

    pub fn damage(&self) -> u32 {
        self.damage
    }
}

impl From<(HeroStatistics, GameplayConstants)> for HeroBonuses {
    fn from((hero, gameplay_constants): (HeroStatistics, GameplayConstants)) -> Self {
        let strength_bonuses = gameplay_constants.strength_bonuses();
        let agility_bonuses = gameplay_constants.agility_bonuses();
        let intelligence_bonuses = gameplay_constants.intelligence_bonuses();
        let strength = hero.strength();
        let intelligence = hero.intelligence();
        let strength_figure = CountFigure::from(strength.point_count());
        let agility_figure = CountFigure::from(hero.agility().bonus_point_count());
        let intelligence_figure = CountFigure::from(intelligence.point_count());
        let primary_count = hero.primary_statistic().bonus_point_count();
        let primary_figure = CountFigure::from(primary_count);
        let attack_bonus = f32::from(strength_bonuses.attack_bonus());
        let damage_count = FloorCount::from(primary_figure.figure() * attack_bonus);
        Self {
            hit_point_count: strength.bonus_point_count() * strength_bonuses.hit_point_bonus(),
            hit_point_regeneration: strength_figure.figure()
                * f32::from(strength_bonuses.regeneration_bonus()),
            mana_point_count: intelligence.bonus_point_count() * intelligence_bonuses.mana_bonus(),
            mana_regeneration: intelligence_figure.figure()
                * f32::from(intelligence_bonuses.regeneration_bonus()),
            armor: agility_figure.figure() * f32::from(agility_bonuses.defense_bonus()),
            damage: damage_count.count().max(primary_count),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use warcraft_core_quantity::GrowthRate;
    use warcraft_core_unit::{
        AttributeBase, AttributeGrowth, HeroAttributes, ManaPool, PrimaryAttribute,
    };

    #[test]
    fn every_attribute_raises_the_figures_of_its_own() {
        let base = AttributeBase::from((20, 10, 16));
        let growth_rate = GrowthRate::from(2000);
        let growth = AttributeGrowth::from((growth_rate, growth_rate, growth_rate));
        let mana_pool = ManaPool::default();
        let hero_attributes = HeroAttributes::from((
            mana_pool,
            base,
            growth,
            PrimaryAttribute::Strength,
        ));
        let hero = HeroStatistics::from((hero_attributes, 3));

        let hero_bonuses = HeroBonuses::from((hero, GameplayConstants::default()));

        assert_eq!(hero_bonuses.hit_point_count(), 100);
        assert_eq!(hero_bonuses.hit_point_regeneration(), 24.0 * 0.05);
        assert_eq!(hero_bonuses.mana_point_count(), 60);
        assert_eq!(hero_bonuses.mana_regeneration(), 20.0 * 0.05);
        assert_eq!(hero_bonuses.armor(), 4.0 * 0.3);
        assert_eq!(hero_bonuses.damage(), 4);
    }
}
