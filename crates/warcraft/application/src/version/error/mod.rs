use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;
use std::num::ParseIntError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VersionError {
    SegmentCount {
        segment_count: usize,
    },
    Segment {
        segment_text: String,
        error: ParseIntError,
    },
    Sign {
        segment_text: String,
    },
}

impl Layer for VersionError {
    type Layer = ApplicationLayer;
}

impl fmt::Display for VersionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SegmentCount { segment_count } => write!(
                formatter,
                "a version has the segments major.minor.patch.build, and this text has {segment_count}"
            ),
            Self::Segment {
                segment_text,
                error,
            } => write!(
                formatter,
                "the segment `{segment_text}` of the version is no decimal count: {error}"
            ),
            Self::Sign { segment_text } => {
                write!(
                    formatter,
                    "the segment `{segment_text}` of the version starts with a sign"
                )
            }
        }
    }
}

impl core::error::Error for VersionError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_names_what_is_wrong_with_the_version() {
        let error = "x".parse::<u32>().unwrap_err();
        let errors = [
            VersionError::SegmentCount { segment_count: 3 },
            VersionError::Segment {
                segment_text: String::from("x"),
                error,
            },
            VersionError::Sign {
                segment_text: String::from("+1"),
            },
        ];

        let texts = errors.map(|version_error| version_error.to_string());

        let expectation = [
            "a version has the segments major.minor.patch.build, and this text has 3",
            "the segment `x` of the version is no decimal count: invalid digit found in string",
            "the segment `+1` of the version starts with a sign",
        ];
        assert_eq!(texts, expectation);
    }
}
