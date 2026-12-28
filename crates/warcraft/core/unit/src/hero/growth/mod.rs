use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_quantity::GrowthRate;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct AttributeGrowth {
    strength: GrowthRate,
    agility: GrowthRate,
    intelligence: GrowthRate,
}

impl Layer for AttributeGrowth {
    type Layer = DomainLayer;
}

impl ValueObject for AttributeGrowth {}

impl AttributeGrowth {
    pub fn strength(&self) -> GrowthRate {
        self.strength
    }

    pub fn agility(&self) -> GrowthRate {
        self.agility
    }

    pub fn intelligence(&self) -> GrowthRate {
        self.intelligence
    }
}

impl From<(GrowthRate, GrowthRate, GrowthRate)> for AttributeGrowth {
    fn from((strength, agility, intelligence): (GrowthRate, GrowthRate, GrowthRate)) -> Self {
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
    fn a_growth_contains_the_rate_of_every_attribute() {
        let [strength, agility, intelligence] = [2700, 1500, 1800].map(GrowthRate::from);

        let growth = AttributeGrowth::from((strength, agility, intelligence));

        assert_eq!(growth.strength(), GrowthRate::from(2700));
        assert_eq!(growth.agility(), GrowthRate::from(1500));
        assert_eq!(growth.intelligence(), GrowthRate::from(1800));
    }
}
