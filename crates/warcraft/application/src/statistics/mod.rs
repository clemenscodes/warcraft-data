mod armor;
pub mod attack;
mod blueprint;
pub mod damage;
mod effective_hit_points;
mod evasion;
mod gain;
pub mod hero;
mod hit_points;
mod mana;
pub mod regeneration;

use crate::combat::DefenseType;
pub use armor::ArmorFigure;
use attack::AttackStatistics;
pub use blueprint::UnitStatisticsBlueprint;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
pub use effective_hit_points::EffectiveHitPoints;
pub use evasion::Evasion;
pub use gain::Gain;
use hero::HeroStatistics;
pub use hit_points::HitPoints;
pub use mana::Mana;
use regeneration::{HitPointRegeneration, ManaRegeneration};

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct UnitStatistics {
    statistics: warcraft_core_statistics::UnitStatistics,
}

impl Layer for UnitStatistics {
    type Layer = ApplicationLayer;
}

impl ReadModel for UnitStatistics {}

impl UnitStatistics {
    pub fn hit_points(&self) -> HitPoints {
        HitPoints::from(self.statistics.hit_points())
    }

    pub fn hit_point_regeneration(&self) -> HitPointRegeneration {
        HitPointRegeneration::from(self.statistics.hit_point_regeneration())
    }

    pub fn mana(&self) -> Mana {
        Mana::from(self.statistics.mana())
    }

    pub fn mana_regeneration(&self) -> ManaRegeneration {
        ManaRegeneration::from(self.statistics.mana_regeneration())
    }

    pub fn armor(&self) -> ArmorFigure {
        ArmorFigure::from(self.statistics.armor())
    }

    pub fn defense_type(&self) -> DefenseType {
        DefenseType::from(self.statistics.defense_type())
    }

    pub fn effective_hit_points(&self) -> EffectiveHitPoints {
        EffectiveHitPoints::from(self.statistics.effective_hit_points())
    }

    pub fn evasion(&self) -> Evasion {
        Evasion::from(self.statistics.evasion())
    }

    pub fn maybe_attack(&self) -> Option<AttackStatistics> {
        self.statistics.maybe_attack().map(AttackStatistics::from)
    }

    pub fn maybe_hero(&self) -> Option<HeroStatistics> {
        self.statistics.maybe_hero().map(HeroStatistics::from)
    }
}

impl From<UnitStatisticsBlueprint> for UnitStatistics {
    fn from(blueprint: UnitStatisticsBlueprint) -> Self {
        let UnitStatisticsBlueprint {
            combat,
            hero_attributes,
            hero_level,
            evasion,
            gameplay_constants,
        } = blueprint;
        let statistics = warcraft_core_statistics::UnitStatistics::from(
            warcraft_core_statistics::UnitStatisticsBlueprint {
                combat: warcraft_core_unit::UnitCombat::from(combat),
                hero_attributes: hero_attributes.map(warcraft_core_unit::HeroAttributes::from),
                hero_level,
                evasion: warcraft_core_statistics::Evasion::from(evasion),
                gameplay_constants: warcraft_core_balance::GameplayConstants::from(
                    gameplay_constants,
                ),
            },
        );
        Self { statistics }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::tests::fixture::catalog_factory;
    use crate::combat::AttackType;
    use crate::identity::ObjectIdentity;
    use crate::unit::{PrimaryAttribute, RegenerationType};
    use attack::{AttackRange, AttackSpeed};
    use damage::DamageRate;

    #[test]
    fn the_figures_of_a_hero_are_the_figures_of_the_core() {
        let catalog = catalog_factory();
        let definition = catalog.maybe_unit(ObjectIdentity::new("Hpal")).unwrap();
        let hero_attributes = definition.maybe_hero_attributes();
        let gameplay_constants = catalog.gameplay_constants();
        let blueprint = UnitStatisticsBlueprint {
            combat: definition.combat(),
            hero_attributes,
            hero_level: 5,
            evasion: Evasion::from(0.25),
            gameplay_constants,
        };
        let core_statistics = warcraft_core_statistics::UnitStatistics::from(
            warcraft_core_statistics::UnitStatisticsBlueprint {
                combat: warcraft_core_unit::UnitCombat::from(blueprint.combat),
                hero_attributes: hero_attributes.map(warcraft_core_unit::HeroAttributes::from),
                hero_level: 5,
                evasion: warcraft_core_statistics::Evasion::from(0.25),
                gameplay_constants: warcraft_core_balance::GameplayConstants::from(
                    gameplay_constants,
                ),
            },
        );

        let statistics = UnitStatistics::from(blueprint);

        let core_attack = core_statistics.maybe_attack().unwrap();
        let attack = statistics.maybe_attack().unwrap();
        let core_hero = core_statistics.maybe_hero().unwrap();
        let hero = statistics.maybe_hero().unwrap();
        let core_growth = core_hero.strength().growth();
        let growth = hero.strength().growth();
        assert_eq!(
            statistics.hit_points().point_count(),
            core_statistics.hit_points().point_count()
        );
        assert_eq!(
            statistics.hit_point_regeneration().figure(),
            core_statistics.hit_point_regeneration().figure()
        );
        assert_eq!(
            statistics.hit_point_regeneration().is_zero(),
            core_statistics.hit_point_regeneration().is_zero()
        );
        assert_eq!(
            statistics.mana().point_count(),
            core_statistics.mana().point_count()
        );
        assert_eq!(
            statistics.mana().is_zero(),
            core_statistics.mana().is_zero()
        );
        assert_eq!(
            statistics.mana_regeneration().figure(),
            core_statistics.mana_regeneration().figure()
        );
        assert_eq!(
            statistics.mana_regeneration().is_zero(),
            core_statistics.mana_regeneration().is_zero()
        );
        assert_eq!(
            statistics.armor().figure(),
            core_statistics.armor().figure()
        );
        assert_eq!(
            statistics.armor().resolve_survival_factor(),
            core_statistics.armor().resolve_survival_factor()
        );
        assert_eq!(
            statistics.effective_hit_points().figure(),
            core_statistics.effective_hit_points().figure()
        );
        assert_eq!(
            statistics.evasion().chance(),
            core_statistics.evasion().chance()
        );
        assert_eq!(
            statistics.evasion().percent(),
            core_statistics.evasion().percent()
        );
        assert_eq!(
            statistics.evasion().is_zero(),
            core_statistics.evasion().is_zero()
        );
        assert_eq!(
            statistics.evasion().resolve_survival_factor(),
            core_statistics.evasion().resolve_survival_factor()
        );
        assert_eq!(
            attack.damage_range().minimum_damage(),
            core_attack.damage_range().minimum_damage()
        );
        assert_eq!(
            attack.damage_range().maximum_damage(),
            core_attack.damage_range().maximum_damage()
        );
        assert_eq!(attack.range().distance(), core_attack.range().distance());
        assert_eq!(attack.range().is_zero(), core_attack.range().is_zero());
        assert_eq!(attack.speed().cooldown(), core_attack.speed().cooldown());
        assert_eq!(
            hero.strength().point_count(),
            core_hero.strength().point_count()
        );
        assert_eq!(
            hero.strength().bonus_point_count(),
            core_hero.strength().bonus_point_count()
        );
        assert_eq!(
            hero.agility().point_count(),
            core_hero.agility().point_count()
        );
        assert_eq!(
            hero.agility().bonus_point_count(),
            core_hero.agility().bonus_point_count()
        );
        assert_eq!(
            hero.intelligence().point_count(),
            core_hero.intelligence().point_count()
        );
        assert_eq!(
            hero.intelligence().bonus_point_count(),
            core_hero.intelligence().bonus_point_count()
        );
        assert_eq!(
            hero.primary_statistic().point_count(),
            core_hero.primary_statistic().point_count()
        );
        assert_eq!(
            hero.primary_statistic().bonus_point_count(),
            core_hero.primary_statistic().bonus_point_count()
        );
        assert_eq!(growth.figure(), core_growth.figure());
        assert_eq!(growth.is_zero(), core_growth.is_zero());
        assert_eq!(
            attack.maybe_damage_rate().map(|rate| rate.figure()),
            core_attack.maybe_damage_rate().map(|rate| rate.figure())
        );
        assert_eq!(attack.attack_type(), AttackType::HeroAttack);
        assert_eq!(statistics.defense_type(), DefenseType::HeroArmor);
        assert_eq!(hero.primary_attribute(), PrimaryAttribute::Strength);
        assert_eq!(
            statistics.hit_point_regeneration().regeneration_type(),
            RegenerationType::AnyTime
        );
    }

    #[test]
    fn a_figure_is_made_from_its_number() {
        let figure = 1.5;

        let figures = [
            ArmorFigure::from(figure).figure(),
            Gain::from(figure).figure(),
            ManaRegeneration::from(figure).figure(),
            DamageRate::from(figure).figure(),
            AttackSpeed::from(figure).cooldown(),
        ];

        let point_counts = [
            HitPoints::from(7).point_count(),
            Mana::from(7).point_count(),
            AttackRange::from(7).distance(),
        ];
        assert_eq!(figures, [figure; 5]);
        assert_eq!(point_counts, [7; 3]);
    }
}
