mod range;
mod speed;

use crate::count_figure::CountFigure;
use crate::damage::{DamageRange, DamageRate};
use domain_driven_design_application::layer::{DomainLayer, Layer};
pub use range::AttackRange;
pub use speed::AttackSpeed;
use warcraft_core_combat::AttackType;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct AttackStatistics {
    damage_range: DamageRange,
    range: AttackRange,
    speed: AttackSpeed,
    attack_type: AttackType,
}

impl Layer for AttackStatistics {
    type Layer = DomainLayer;
}

impl AttackStatistics {
    pub fn damage_range(&self) -> DamageRange {
        self.damage_range
    }

    pub fn range(&self) -> AttackRange {
        self.range
    }

    pub fn speed(&self) -> AttackSpeed {
        self.speed
    }

    pub fn attack_type(&self) -> AttackType {
        self.attack_type
    }

    pub fn maybe_damage_rate(&self) -> Option<DamageRate> {
        let cooldown = self.speed.cooldown();
        let minimum_figure = CountFigure::from(self.damage_range.minimum_damage());
        let maximum_figure = CountFigure::from(self.damage_range.maximum_damage());
        let average_damage = (minimum_figure.figure() + maximum_figure.figure()) / 2.0;
        (cooldown > 0.0).then(|| DamageRate::from(average_damage / cooldown))
    }
}

impl From<(DamageRange, AttackRange, AttackSpeed, AttackType)> for AttackStatistics {
    fn from(
        (damage_range, range, speed, attack_type): (
            DamageRange,
            AttackRange,
            AttackSpeed,
            AttackType,
        ),
    ) -> Self {
        Self {
            damage_range,
            range,
            speed,
            attack_type,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_statistics_contain_every_figure_of_an_attack() {
        let damage_range = DamageRange::from((24, 27));
        let range = AttackRange::from(600);
        let speed = AttackSpeed::from(1.35);
        let attack_type = AttackType::PierceAttack;

        let attack = AttackStatistics::from((damage_range, range, speed, attack_type));

        assert_eq!(attack.damage_range(), damage_range);
        assert_eq!(attack.range(), range);
        assert_eq!(attack.speed(), speed);
        assert_eq!(attack.attack_type(), AttackType::PierceAttack);
    }

    #[test]
    fn the_damage_rate_is_the_average_damage_over_the_cooldown() {
        let attack = AttackStatistics {
            damage_range: DamageRange::from((24, 27)),
            speed: AttackSpeed::from(1.35),
            ..AttackStatistics::default()
        };

        let damage_rate = attack.maybe_damage_rate();

        assert!(damage_rate.is_some_and(|rate| (rate.figure() - 18.888).abs() < 0.01));
    }

    #[test]
    fn an_attack_without_a_cooldown_has_no_damage_rate() {
        let attack = AttackStatistics::default();

        let damage_rate = attack.maybe_damage_rate();

        assert_eq!(damage_rate, None);
    }
}
