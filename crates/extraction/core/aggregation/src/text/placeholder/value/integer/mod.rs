use domain_driven_design_application::layer::{DomainLayer, Layer};

const FRACTION_LIMIT: f32 = 8388608.0;
const HALF: f64 = 0.5;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub(super) struct NearestInteger {
    integer: f32,
}

impl Layer for NearestInteger {
    type Layer = DomainLayer;
}

impl NearestInteger {
    pub(super) fn integer(&self) -> f32 {
        self.integer
    }
}

impl From<f32> for NearestInteger {
    fn from(quantity: f32) -> Self {
        let integer = if quantity.abs() < FRACTION_LIMIT {
            let half = HALF.copysign(f64::from(quantity));
            let count = (f64::from(quantity) + half) as i32;
            count as f32
        } else {
            quantity
        };
        Self { integer }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_integer_of_a_half_is_the_one_farther_from_zero() {
        let quantities = [2.5, -2.5, 2.4, -0.2, 0.49999997, 8388609.0];

        let integers = quantities.map(|quantity| NearestInteger::from(quantity).integer());

        assert_eq!(integers, [3.0, -3.0, 2.0, 0.0, 0.0, 8388609.0]);
    }
}
