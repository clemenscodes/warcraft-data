use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct Chance {
    permille: u16,
}

impl Layer for Chance {
    type Layer = DomainLayer;
}

impl ValueObject for Chance {}

impl Chance {
    pub fn permille(&self) -> u16 {
        self.permille
    }

    pub fn is_zero(&self) -> bool {
        self.permille == 0
    }
}

impl From<u16> for Chance {
    fn from(permille: u16) -> Self {
        Self { permille }
    }
}

impl From<Chance> for f32 {
    fn from(chance: Chance) -> Self {
        chance.permille as Self / 1000.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chance_yields_its_permille() {
        let permille: u16 = 150;

        let chance = Chance::from(permille);

        assert_eq!(chance.permille(), 150);
    }

    #[test]
    fn a_chance_converts_into_a_float() {
        let expectation = 0.15;

        let chance = Chance::from(150);

        assert_eq!(f32::from(chance), expectation);
    }

    #[test]
    fn a_chance_is_zero_only_without_a_permille() {
        let chance = Chance::from(1);
        let default_chance = Chance::from(0);

        let zeros = [chance.is_zero(), default_chance.is_zero()];

        assert_eq!(zeros, [false, true]);
    }
}
