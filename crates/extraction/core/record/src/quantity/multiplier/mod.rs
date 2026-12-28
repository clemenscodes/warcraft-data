use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct Multiplier {
    thousandth_count: u32,
}

impl Layer for Multiplier {
    type Layer = DomainLayer;
}

impl ValueObject for Multiplier {}

impl Multiplier {
    pub fn thousandth_count(&self) -> u32 {
        self.thousandth_count
    }
}

impl From<u32> for Multiplier {
    fn from(thousandth_count: u32) -> Self {
        Self { thousandth_count }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_multiplier_yields_its_thousandth_count() {
        let thousandth_count: u32 = 2000;

        let multiplier = Multiplier::from(thousandth_count);

        assert_eq!(multiplier.thousandth_count(), 2000);
    }
}
