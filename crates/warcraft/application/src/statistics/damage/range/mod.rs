use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct DamageRange {
    damage: warcraft_core_statistics::DamageRange,
}

impl Layer for DamageRange {
    type Layer = ApplicationLayer;
}

impl ReadModel for DamageRange {}

impl DamageRange {
    pub fn minimum_damage(&self) -> u32 {
        self.damage.minimum_damage()
    }

    pub fn maximum_damage(&self) -> u32 {
        self.damage.maximum_damage()
    }
}

impl From<warcraft_core_statistics::DamageRange> for DamageRange {
    fn from(damage: warcraft_core_statistics::DamageRange) -> Self {
        Self { damage }
    }
}
