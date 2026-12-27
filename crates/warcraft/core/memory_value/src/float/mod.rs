use crate::block::MemoryBlock;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use serde::{Deserialize, Serialize};
use std::fmt;

const LEAST_DECIMAL: f32 = 1e-6;
const EXPONENT_START: f32 = 1e13;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy, Default, Deserialize, Serialize)]
#[serde(from = "f32", into = "f32")]
pub struct Float {
    block: MemoryBlock<4>,
}

impl Layer for Float {
    type Layer = DomainLayer;
}

impl ValueObject for Float {}

impl Float {
    pub fn float(&self) -> f32 {
        f32::from(*self)
    }
}

impl From<f32> for Float {
    fn from(float: f32) -> Self {
        let bytes = float.to_le_bytes();
        let block = MemoryBlock::from(bytes);
        Self { block }
    }
}

impl From<MemoryBlock<4>> for Float {
    fn from(block: MemoryBlock<4>) -> Self {
        Self { block }
    }
}

impl From<Float> for f32 {
    fn from(float: Float) -> Self {
        let bytes = <[u8; 4]>::from(float.block);
        Self::from_le_bytes(bytes)
    }
}

impl fmt::Display for Float {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let float = self.float();
        let magnitude = float.abs();
        if !float.is_finite() {
            return formatter.write_str("null");
        }
        let shortest_text = format!("{float:e}");
        let mantissa = shortest_text.split('e').next().unwrap_or_default();
        let digit_count = mantissa.chars().filter(char::is_ascii_digit).count();
        let fraction_digit_count = digit_count.saturating_sub(1);
        let exponent_text = format!("{float:.fraction_digit_count$e}");
        if magnitude >= EXPONENT_START {
            let text = exponent_text.replace('e', "e+");
            formatter.write_str(&text)
        } else if magnitude > 0.0 && magnitude < LEAST_DECIMAL {
            formatter.write_str(&exponent_text)
        } else {
            let decimal_outcome = exponent_text.parse::<f64>();
            decimal_outcome.map_or(Err(fmt::Error), |decimal| {
                let fraction_mark = if decimal.fract() == 0.0 { ".0" } else { "" };
                write!(formatter, "{decimal}{fraction_mark}")
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_float_yields_the_value_it_is_made_from() {
        let value = 1.5;

        let float = Float::from(value);

        let block = MemoryBlock::from([0, 0, 0xC0, 0x3F]);
        assert_eq!(f32::from(float), value);
        assert_eq!(Float::from(block), float);
    }

    #[test]
    fn a_float_survives_its_serialization() {
        let float = Float::from(1.5);

        let json = serde_json::to_string(&float).unwrap();

        let float_copy: Float = serde_json::from_str(&json).unwrap();
        assert_eq!(json, "1.5");
        assert_eq!(float_copy, float);
    }

    #[test]
    fn a_float_reads_as_json_writes_it() {
        let float_values = [
            0.0,
            -0.0,
            1.0,
            0.1,
            -270.25,
            1e-6,
            1e12,
            16777216.0,
            9999999000000.0,
            1e13,
            f32::MIN,
            f32::MAX,
            f32::MIN_POSITIVE,
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
        ];
        let values = (0..u32::MAX).step_by(65521).map(f32::from_bits);
        let floats = values.chain(float_values).map(Float::from);
        let floats = Vec::from_iter(floats);

        let texts = floats.iter().filter(|float| {
            let expectation = serde_json::to_string_pretty(float).unwrap();
            float.to_string() != expectation
        });

        let expectation: [&Float; 0] = [];
        assert_eq!(Vec::from_iter(texts), expectation);
    }

    #[test]
    fn a_float_of_the_memory_has_a_fixed_layout() {
        let expectation = [4, 1];

        let layout = [size_of::<Float>(), align_of::<Float>()];

        assert_eq!(layout, expectation);
    }
}
