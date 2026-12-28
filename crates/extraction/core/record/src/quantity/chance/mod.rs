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
}

impl From<u16> for Chance {
    fn from(permille: u16) -> Self {
        Self { permille }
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
}
