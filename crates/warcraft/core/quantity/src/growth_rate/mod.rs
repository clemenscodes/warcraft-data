use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct GrowthRate {
    thousandth_count: u32,
}

impl Layer for GrowthRate {
    type Layer = DomainLayer;
}

impl ValueObject for GrowthRate {}

impl GrowthRate {
    pub fn thousandth_count(&self) -> u32 {
        self.thousandth_count
    }
}

impl From<u32> for GrowthRate {
    fn from(thousandth_count: u32) -> Self {
        Self { thousandth_count }
    }
}

impl From<GrowthRate> for f32 {
    fn from(growth_rate: GrowthRate) -> Self {
        growth_rate.thousandth_count as Self / 1000.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_growth_rate_yields_its_thousandth_count() {
        let thousandth_count: u32 = 2700;

        let growth_rate = GrowthRate::from(thousandth_count);

        assert_eq!(growth_rate.thousandth_count(), 2700);
    }

    #[test]
    fn a_growth_rate_converts_into_a_float() {
        let expectation = 2.7;

        let growth_rate = GrowthRate::from(2700);

        assert_eq!(f32::from(growth_rate), expectation);
    }
}
