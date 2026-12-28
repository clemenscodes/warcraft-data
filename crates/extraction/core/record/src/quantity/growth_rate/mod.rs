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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_growth_rate_yields_its_thousandth_count() {
        let thousandth_count: u32 = 2700;

        let growth_rate = GrowthRate::from(thousandth_count);

        assert_eq!(growth_rate.thousandth_count(), 2700);
    }
}
