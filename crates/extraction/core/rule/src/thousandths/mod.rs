use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

const HALF: f64 = 0.5;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct Thousandths {
    count: i64,
}

impl Layer for Thousandths {
    type Layer = DomainLayer;
}

impl ValueObject for Thousandths {}

impl From<f32> for Thousandths {
    fn from(quantity: f32) -> Self {
        let thousandths = f64::from(quantity * 1000.0);
        let half = HALF.copysign(thousandths);
        let count = (thousandths + half) as i64;
        Self { count }
    }
}

impl From<Thousandths> for i32 {
    fn from(thousandths: Thousandths) -> Self {
        let Thousandths { count } = thousandths;
        count.clamp(i64::from(Self::MIN), i64::from(Self::MAX)) as Self
    }
}

impl From<Thousandths> for u32 {
    fn from(thousandths: Thousandths) -> Self {
        let Thousandths { count } = thousandths;
        count.clamp(0, i64::from(Self::MAX)) as Self
    }
}

impl From<Thousandths> for u16 {
    fn from(thousandths: Thousandths) -> Self {
        let Thousandths { count } = thousandths;
        count.clamp(0, 1000) as Self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_signed_count_is_rounded() {
        let quantities = [-1.5, 0.0004, 0.0005, f32::MAX, f32::MIN];

        let counts = quantities.map(|quantity| i32::from(Thousandths::from(quantity)));

        assert_eq!(counts, [-1500, 0, 1, i32::MAX, i32::MIN]);
    }

    #[test]
    fn an_unsigned_count_is_never_below_zero() {
        let quantities = [-1.5, 7.5, f32::NAN, f32::INFINITY];

        let counts = quantities.map(|quantity| u32::from(Thousandths::from(quantity)));

        assert_eq!(counts, [0, 7500, 0, u32::MAX]);
    }

    #[test]
    fn a_probability_is_at_most_a_thousand_thousandths() {
        let quantities = [-0.1, 0.07, 1.0, 10.0];

        let counts = quantities.map(|quantity| u16::from(Thousandths::from(quantity)));

        assert_eq!(counts, [0, 70, 1000, 1000]);
    }
}
