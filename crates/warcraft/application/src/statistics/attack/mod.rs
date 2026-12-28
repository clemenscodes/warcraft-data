mod range;
mod speed;

use crate::combat::AttackType;
use crate::statistics::damage::{DamageRange, DamageRate};
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
pub use range::AttackRange;
pub use speed::AttackSpeed;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct AttackStatistics {
    attack: warcraft_core_statistics::AttackStatistics,
}

impl Layer for AttackStatistics {
    type Layer = ApplicationLayer;
}

impl ReadModel for AttackStatistics {}

impl AttackStatistics {
    pub fn damage_range(&self) -> DamageRange {
        DamageRange::from(self.attack.damage_range())
    }

    pub fn range(&self) -> AttackRange {
        AttackRange::from(self.attack.range())
    }

    pub fn speed(&self) -> AttackSpeed {
        AttackSpeed::from(self.attack.speed())
    }

    pub fn attack_type(&self) -> AttackType {
        AttackType::from(self.attack.attack_type())
    }

    pub fn maybe_damage_rate(&self) -> Option<DamageRate> {
        self.attack.maybe_damage_rate().map(DamageRate::from)
    }
}

impl From<warcraft_core_statistics::AttackStatistics> for AttackStatistics {
    fn from(attack: warcraft_core_statistics::AttackStatistics) -> Self {
        Self { attack }
    }
}
