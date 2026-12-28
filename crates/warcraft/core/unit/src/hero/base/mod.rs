use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct AttributeBase {
    strength: u32,
    agility: u32,
    intelligence: u32,
}

impl Layer for AttributeBase {
    type Layer = DomainLayer;
}

impl ValueObject for AttributeBase {}

impl AttributeBase {
    pub fn strength(&self) -> u32 {
        self.strength
    }

    pub fn agility(&self) -> u32 {
        self.agility
    }

    pub fn intelligence(&self) -> u32 {
        self.intelligence
    }
}

impl From<(u32, u32, u32)> for AttributeBase {
    fn from((strength, agility, intelligence): (u32, u32, u32)) -> Self {
        Self {
            strength,
            agility,
            intelligence,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_base_contains_the_points_of_every_attribute() {
        let (strength, agility, intelligence) = (23, 11, 17);

        let base = AttributeBase::from((strength, agility, intelligence));

        assert_eq!(base.strength(), 23);
        assert_eq!(base.agility(), 11);
        assert_eq!(base.intelligence(), 17);
    }
}
