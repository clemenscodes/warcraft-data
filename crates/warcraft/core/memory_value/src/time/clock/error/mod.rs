use domain_driven_design_core::layer::{DomainLayer, Layer};
use std::fmt;
use std::num::ParseIntError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClockError {
    Segment { error: ParseIntError },
    SegmentCount { segment_count: usize },
    Overflow { second_count: u64 },
}

impl Layer for ClockError {
    type Layer = DomainLayer;
}

impl fmt::Display for ClockError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Segment { error } => {
                write!(formatter, "a segment of the clock is no count: {error}")
            }
            Self::SegmentCount { segment_count } => write!(
                formatter,
                "a clock has hours, minutes and seconds, and this text has {segment_count} segments"
            ),
            Self::Overflow { second_count } => write!(
                formatter,
                "the {second_count} seconds of the clock are more than a time of the game contains"
            ),
        }
    }
}

impl core::error::Error for ClockError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_names_what_is_wrong_with_the_clock() {
        let error = "x".parse::<u32>().unwrap_err();
        let errors = [
            ClockError::Segment { error },
            ClockError::SegmentCount { segment_count: 2 },
            ClockError::Overflow {
                second_count: 4294968,
            },
        ];

        let texts = errors.map(|clock_error| clock_error.to_string());

        let expectation = [
            "a segment of the clock is no count: invalid digit found in string",
            "a clock has hours, minutes and seconds, and this text has 2 segments",
            "the 4294968 seconds of the clock are more than a time of the game contains",
        ];
        assert_eq!(texts, expectation);
    }
}
