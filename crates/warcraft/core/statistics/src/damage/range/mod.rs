use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct DamageRange {
    minimum_damage: u32,
    maximum_damage: u32,
}

impl Layer for DamageRange {
    type Layer = DomainLayer;
}

impl ValueObject for DamageRange {}

impl DamageRange {
    pub fn minimum_damage(&self) -> u32 {
        self.minimum_damage
    }

    pub fn maximum_damage(&self) -> u32 {
        self.maximum_damage
    }
}

impl From<(u32, u32)> for DamageRange {
    fn from((minimum_damage, maximum_damage): (u32, u32)) -> Self {
        Self {
            minimum_damage,
            maximum_damage,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_range_contains_the_lowest_and_the_highest_damage() {
        let minimum_damage = 24;
        let maximum_damage = 27;

        let damage_range = DamageRange::from((minimum_damage, maximum_damage));

        assert_eq!(damage_range.minimum_damage(), 24);
        assert_eq!(damage_range.maximum_damage(), 27);
    }
}
