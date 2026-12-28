use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct RegenerationRate {
    thousandth_count: u32,
}

impl Layer for RegenerationRate {
    type Layer = DomainLayer;
}

impl ValueObject for RegenerationRate {}

impl RegenerationRate {
    pub fn thousandth_count(&self) -> u32 {
        self.thousandth_count
    }
}

impl From<u32> for RegenerationRate {
    fn from(thousandth_count: u32) -> Self {
        Self { thousandth_count }
    }
}

impl From<RegenerationRate> for f32 {
    fn from(regeneration_rate: RegenerationRate) -> Self {
        regeneration_rate.thousandth_count as Self / 1000.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_regeneration_rate_yields_its_thousandth_count() {
        let thousandth_count: u32 = 250;

        let regeneration_rate = RegenerationRate::from(thousandth_count);

        assert_eq!(regeneration_rate.thousandth_count(), 250);
    }

    #[test]
    fn a_regeneration_rate_converts_into_a_float() {
        let expectation = 0.25;

        let regeneration_rate = RegenerationRate::from(250);

        assert_eq!(f32::from(regeneration_rate), expectation);
    }
}
