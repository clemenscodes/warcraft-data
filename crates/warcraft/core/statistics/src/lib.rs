#![no_std]

mod armor;
mod attack;
mod blueprint;
mod count_figure;
mod damage;
mod effective_hit_points;
mod evasion;
mod floor_count;
mod gain;
mod hero;
mod hit_points;
mod mana;
mod matchup;
mod regeneration;

pub use armor::ArmorFigure;
pub use attack::{AttackRange, AttackSpeed, AttackStatistics};
pub use blueprint::UnitStatisticsBlueprint;
pub use damage::{DamageRange, DamageRate};
use domain_driven_design_application::layer::{DomainLayer, Layer};
pub use effective_hit_points::EffectiveHitPoints;
pub use evasion::Evasion;
pub use gain::Gain;
use hero::HeroBonuses;
pub use hero::{AttributeStatistic, HeroStatistics};
pub use hit_points::HitPoints;
pub use mana::Mana;
pub use matchup::{Matchup, MatchupStrength};
pub use regeneration::{HitPointRegeneration, ManaRegeneration};
use warcraft_core_combat::DefenseType;
use warcraft_core_unit::{ManaPool, UnitAttack};

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct UnitStatistics {
    hit_points: HitPoints,
    hit_point_regeneration: HitPointRegeneration,
    mana: Mana,
    mana_regeneration: ManaRegeneration,
    armor: ArmorFigure,
    defense_type: DefenseType,
    effective_hit_points: EffectiveHitPoints,
    evasion: Evasion,
    attack: Option<AttackStatistics>,
    hero: Option<HeroStatistics>,
}

impl Layer for UnitStatistics {
    type Layer = DomainLayer;
}

impl UnitStatistics {
    pub fn hit_points(&self) -> HitPoints {
        self.hit_points
    }

    pub fn hit_point_regeneration(&self) -> HitPointRegeneration {
        self.hit_point_regeneration
    }

    pub fn mana(&self) -> Mana {
        self.mana
    }

    pub fn mana_regeneration(&self) -> ManaRegeneration {
        self.mana_regeneration
    }

    pub fn armor(&self) -> ArmorFigure {
        self.armor
    }

    pub fn defense_type(&self) -> DefenseType {
        self.defense_type
    }

    pub fn effective_hit_points(&self) -> EffectiveHitPoints {
        self.effective_hit_points
    }

    pub fn evasion(&self) -> Evasion {
        self.evasion
    }

    pub fn maybe_attack(&self) -> Option<AttackStatistics> {
        self.attack
    }

    pub fn maybe_hero(&self) -> Option<HeroStatistics> {
        self.hero
    }

    fn compute_attack(attack: UnitAttack, hero_bonuses: HeroBonuses) -> AttackStatistics {
        let minimum_damage = attack.minimum_damage() + hero_bonuses.damage();
        let maximum_damage = attack.maximum_damage() + hero_bonuses.damage();
        let damage_range = DamageRange::from((minimum_damage, maximum_damage));
        let range = AttackRange::from(attack.range());
        let speed = AttackSpeed::from(f32::from(attack.cooldown()));
        AttackStatistics::from((damage_range, range, speed, attack.attack_type()))
    }

    fn compute_hit_point_regeneration(
        blueprint: UnitStatisticsBlueprint,
        hero_bonuses: HeroBonuses,
    ) -> HitPointRegeneration {
        let combat = blueprint.combat;
        let regeneration_figure = f32::from(combat.hit_point_regeneration())
            + hero_bonuses.hit_point_regeneration();
        HitPointRegeneration::from((regeneration_figure, combat.regeneration_type()))
    }

    fn resolve_mana_pool(blueprint: UnitStatisticsBlueprint) -> ManaPool {
        let hero_attributes = blueprint.hero_attributes;
        let hero_pool = hero_attributes.map(|hero_attributes| hero_attributes.mana_pool());
        let unit_pool = blueprint.combat.maybe_mana_pool();
        hero_pool.or(unit_pool).unwrap_or_default()
    }
}

impl From<UnitStatisticsBlueprint> for UnitStatistics {
    fn from(blueprint: UnitStatisticsBlueprint) -> Self {
        let combat = blueprint.combat;
        let evasion = blueprint.evasion;
        let hero = blueprint
            .hero_attributes
            .map(|hero_attributes| HeroStatistics::from((hero_attributes, blueprint.hero_level)));
        let hero_bonuses = hero
            .map(|hero| HeroBonuses::from((hero, blueprint.gameplay_constants)))
            .unwrap_or_default();
        let mana_pool = Self::resolve_mana_pool(blueprint);
        let mana_figure = f32::from(mana_pool.regeneration()) + hero_bonuses.mana_regeneration();
        let hit_points = HitPoints::from(combat.hit_points() + hero_bonuses.hit_point_count());
        let armor = ArmorFigure::from(f32::from(combat.armor()) + hero_bonuses.armor());
        let attack = combat.maybe_attack();
        Self {
            hit_points,
            hit_point_regeneration: Self::compute_hit_point_regeneration(blueprint, hero_bonuses),
            mana: Mana::from(mana_pool.mana() + hero_bonuses.mana_point_count()),
            mana_regeneration: ManaRegeneration::from(mana_figure),
            armor,
            defense_type: combat.defense_type(),
            effective_hit_points: EffectiveHitPoints::from((hit_points, armor, evasion)),
            evasion,
            attack: attack.map(|attack| Self::compute_attack(attack, hero_bonuses)),
            hero,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use warcraft_core_quantity::{Armor, Cooldown, GrowthRate, RegenerationRate};
    use warcraft_core_unit::{
        AttributeBase, AttributeGrowth, HeroAttributes, PrimaryAttribute, RegenerationType,
        UnitAttackBlueprint, UnitCombat, UnitCombatBlueprint,
    };

    mod fixture {
        use super::{
            Armor, Cooldown, DefenseType, ManaPool, RegenerationRate, RegenerationType, UnitAttack,
            UnitAttackBlueprint, UnitCombat, UnitCombatBlueprint,
        };

        pub fn combat_factory() -> UnitCombat {
            let attack = UnitAttack::from(UnitAttackBlueprint {
                minimum_damage: 24,
                maximum_damage: 27,
                range: 600,
                cooldown: Cooldown::from(1500),
                ..UnitAttackBlueprint::default()
            });
            UnitCombat::from(UnitCombatBlueprint {
                hit_points: 600,
                hit_point_regeneration: RegenerationRate::from(250),
                regeneration_type: RegenerationType::Night,
                armor: Armor::from(2000),
                defense_type: DefenseType::HeavyArmor,
                attack: Some(attack),
                mana_pool: Some(ManaPool::from((200, RegenerationRate::from(500)))),
            })
        }
    }

    #[test]
    fn a_unit_without_attributes_has_the_figures_of_its_combat() {
        let combat = fixture::combat_factory();
        let evasion = Evasion::from(0.2);

        let statistics = UnitStatistics::from(UnitStatisticsBlueprint {
            combat,
            evasion,
            ..UnitStatisticsBlueprint::default()
        });

        let hit_points = HitPoints::from(600);
        let armor = ArmorFigure::from(2.0);
        let effective_hit_points = EffectiveHitPoints::from((hit_points, armor, evasion));
        let hit_point_regeneration = HitPointRegeneration::from((0.25, RegenerationType::Night));
        let damage_range = statistics
            .maybe_attack()
            .map(|attack| attack.damage_range());
        assert_eq!(statistics.hit_points(), hit_points);
        assert_eq!(statistics.hit_point_regeneration(), hit_point_regeneration);
        assert_eq!(statistics.mana(), Mana::from(200));
        assert_eq!(statistics.mana_regeneration(), ManaRegeneration::from(0.5));
        assert_eq!(statistics.armor(), armor);
        assert_eq!(statistics.defense_type(), DefenseType::HeavyArmor);
        assert_eq!(statistics.effective_hit_points(), effective_hit_points);
        assert_eq!(statistics.evasion(), evasion);
        assert_eq!(damage_range, Some(DamageRange::from((24, 27))));
        assert_eq!(statistics.maybe_hero(), None);
    }

    #[test]
    fn a_hero_adds_the_bonuses_of_its_level_to_every_figure() {
        let base = AttributeBase::from((20, 10, 16));
        let growth_rate = GrowthRate::from(2000);
        let growth = AttributeGrowth::from((growth_rate, growth_rate, growth_rate));
        let mana_pool = ManaPool::from((240, RegenerationRate::from(10)));
        let hero_attributes = HeroAttributes::from((
            mana_pool,
            base,
            growth,
            PrimaryAttribute::Agility,
        ));

        let statistics = UnitStatistics::from(UnitStatisticsBlueprint {
            combat: fixture::combat_factory(),
            hero_attributes: Some(hero_attributes),
            hero_level: 3,
            ..UnitStatisticsBlueprint::default()
        });

        let damage_range = statistics
            .maybe_attack()
            .map(|attack| attack.damage_range());
        let hero = HeroStatistics::from((hero_attributes, 3));
        assert_eq!(statistics.hit_points(), HitPoints::from(700));
        assert_eq!(
            statistics.hit_point_regeneration().figure(),
            0.25 + 24.0 * 0.05
        );
        assert_eq!(statistics.mana(), Mana::from(300));
        assert_eq!(statistics.mana_regeneration().figure(), 0.01 + 20.0 * 0.05);
        assert_eq!(statistics.armor().figure(), 2.0 + 4.0 * 0.3);
        assert_eq!(damage_range, Some(DamageRange::from((28, 31))));
        assert_eq!(statistics.maybe_hero(), Some(hero));
    }
}
