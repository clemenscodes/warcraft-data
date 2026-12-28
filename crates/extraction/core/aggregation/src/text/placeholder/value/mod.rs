mod integer;

use alloc::format;
use alloc::string::String;
use alloc::string::ToString;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use integer::NearestInteger;

const INTEGER_TOLERANCE: f32 = 1e-4;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct PlaceholderValue {
    text: String,
}

impl Layer for PlaceholderValue {
    type Layer = DomainLayer;
}

impl ValueObject for PlaceholderValue {}

impl PlaceholderValue {
    fn format_integer(quantity: f32) -> String {
        NearestInteger::from(quantity).integer().to_string()
    }

    fn format_decimal(quantity: f32) -> String {
        if (quantity - NearestInteger::from(quantity).integer()).abs() < INTEGER_TOLERANCE {
            Self::format_integer(quantity)
        } else {
            let decimal_text = format!("{quantity:.2}");
            let stripped_text = decimal_text.trim_end_matches('0').trim_end_matches('.');
            String::from(stripped_text)
        }
    }
}

impl From<(&str, &str)> for PlaceholderValue {
    fn from((cell, format_text): (&str, &str)) -> Self {
        let quantity_outcome: Result<f32, _> = cell.parse();
        let text = match (format_text, quantity_outcome) {
            ("", Ok(quantity)) => Self::format_decimal(quantity),
            ("%" | "100%", Ok(quantity)) => Self::format_decimal(quantity * 100.0),
            ("i" | "int", Ok(quantity)) => Self::format_integer(quantity),
            ("f1", Ok(quantity)) => format!("{quantity:.1}"),
            ("f2", Ok(quantity)) => format!("{quantity:.2}"),
            (_, Ok(_) | Err(_)) => String::from(cell),
        };
        Self { text }
    }
}

impl fmt::Display for PlaceholderValue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_format_decides_the_text_of_a_value() {
        let cells = [
            ("12.50", ""),
            ("-0", ""),
            ("0.15", "%"),
            ("0.333", "100%"),
            ("2.6", "i"),
            ("2.4", "int"),
            ("1.25", "f1"),
            ("1.5", "f2"),
            ("1.50", "x"),
            ("Slow", ""),
            ("Slow", "%"),
        ];

        let texts = cells.map(|cell| PlaceholderValue::from(cell).to_string());

        let expectation = [
            "12.5", "0", "15", "33.3", "3", "2", "1.2", "1.50", "1.50", "Slow", "Slow",
        ];
        assert_eq!(texts, expectation);
    }
}
