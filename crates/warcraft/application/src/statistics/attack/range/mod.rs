use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct AttackRange {
    range: warcraft_core_statistics::AttackRange,
}

impl Layer for AttackRange {
    type Layer = ApplicationLayer;
}

impl ReadModel for AttackRange {}

impl AttackRange {
    pub fn distance(&self) -> u32 {
        self.range.distance()
    }

    pub fn is_zero(&self) -> bool {
        self.range.is_zero()
    }
}

impl From<u32> for AttackRange {
    fn from(distance: u32) -> Self {
        let range = warcraft_core_statistics::AttackRange::from(distance);
        Self { range }
    }
}

impl From<warcraft_core_statistics::AttackRange> for AttackRange {
    fn from(range: warcraft_core_statistics::AttackRange) -> Self {
        Self { range }
    }
}
