use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct Chance {
    chance: warcraft_core_quantity::Chance,
}

impl Layer for Chance {
    type Layer = ApplicationLayer;
}

impl ReadModel for Chance {}

impl Chance {
    pub fn permille(&self) -> u16 {
        self.chance.permille()
    }

    pub fn is_zero(&self) -> bool {
        self.chance.is_zero()
    }
}

impl From<u16> for Chance {
    fn from(permille: u16) -> Self {
        let chance = warcraft_core_quantity::Chance::from(permille);
        Self { chance }
    }
}

impl From<warcraft_core_quantity::Chance> for Chance {
    fn from(chance: warcraft_core_quantity::Chance) -> Self {
        Self { chance }
    }
}

impl From<Chance> for f32 {
    fn from(chance: Chance) -> Self {
        Self::from(chance.chance)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chance_reads_in_thousandths_and_as_a_fraction() {
        let chance = Chance::from(500);

        let fraction = f32::from(chance);

        assert_eq!(chance.permille(), 500);
        assert_eq!(fraction, 0.5);
        assert!(!chance.is_zero());
        assert!(Chance::default().is_zero());
    }
}
