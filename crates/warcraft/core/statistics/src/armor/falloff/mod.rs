use domain_driven_design_application::layer::{DomainLayer, Layer};

const FACTOR_LOGARITHM: f64 = -0.06187540625445534;
const LOWEST_EXPONENT: f64 = -128.0;
const HALVING_COUNT: i32 = 10;
const TERM_COUNT: i32 = 8;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub(super) struct ArmorFalloff {
    factor: f32,
}

impl Layer for ArmorFalloff {
    type Layer = DomainLayer;
}

impl ArmorFalloff {
    pub(super) fn factor(&self) -> f32 {
        self.factor
    }
}

impl From<f32> for ArmorFalloff {
    fn from(point_count: f32) -> Self {
        let exponent = (f64::from(point_count) * FACTOR_LOGARITHM).max(LOWEST_EXPONENT);
        let divisor = f64::from(1 << HALVING_COUNT);
        let fraction = exponent / divisor;
        let terms = (1..=TERM_COUNT).rev().map(f64::from);
        let root = terms.fold(1.0, |sum, term| 1.0 + sum * fraction / term);
        let power = (0..HALVING_COUNT).fold(root, |square, _| square * square);
        let factor = power as f32;
        Self { factor }
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;

    const ARMOR_FALLOFF: f64 = 0.94_f32 as f64;

    #[test]
    fn every_hundredth_of_an_armor_has_the_power_of_the_falloff() {
        let mut point_counts = (0..=20000).map(|count| count as f32 / 100.0);

        let is_equal = point_counts.all(|point_count| {
            let factor = ArmorFalloff::from(point_count).factor();
            factor == ARMOR_FALLOFF.powf(f64::from(point_count)) as f32
        });

        assert!(is_equal);
    }

    #[test]
    fn the_falloff_of_an_endless_armor_is_zero() {
        let factor = ArmorFalloff::from(f32::INFINITY).factor();

        assert_eq!(factor, 0.0);
    }
}
