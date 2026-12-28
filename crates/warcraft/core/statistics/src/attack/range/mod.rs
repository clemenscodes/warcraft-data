use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct AttackRange {
    distance: u32,
}

impl Layer for AttackRange {
    type Layer = DomainLayer;
}

impl ValueObject for AttackRange {}

impl AttackRange {
    pub fn distance(&self) -> u32 {
        self.distance
    }

    pub fn is_zero(&self) -> bool {
        self.distance == 0
    }
}

impl From<u32> for AttackRange {
    fn from(distance: u32) -> Self {
        Self { distance }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_range_yields_its_distance() {
        let distance = 600;

        let attack_range = AttackRange::from(distance);

        assert_eq!(attack_range.distance(), 600);
    }

    #[test]
    fn a_range_is_zero_only_without_a_positive_distance() {
        let attack_ranges = [600, 0].map(AttackRange::from);

        let zeros = attack_ranges.map(|attack_range| attack_range.is_zero());

        assert_eq!(zeros, [false, true]);
    }
}
