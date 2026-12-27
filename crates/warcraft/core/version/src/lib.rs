pub mod error;

use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use error::VersionError;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::num::ParseIntError;
use std::str::FromStr;

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Deserialize, Serialize,
)]
pub struct Version {
    #[serde(rename = "major")]
    major_version: u32,
    #[serde(rename = "minor")]
    minor_version: u32,
    patch: u32,
    #[serde(rename = "build")]
    game_build: u64,
}

impl Layer for Version {
    type Layer = DomainLayer;
}

impl ValueObject for Version {}

impl Version {
    pub const SUPPORTED_VERSION: Self = Self {
        major_version: 3,
        minor_version: 0,
        patch: 1,
        game_build: 24371,
    };

    pub const SUPPORTED_VERSION_TEXT: &str = "3.0.1.24371";

    pub fn major_version(&self) -> u32 {
        self.major_version
    }

    pub fn minor_version(&self) -> u32 {
        self.minor_version
    }

    pub fn patch(&self) -> u32 {
        self.patch
    }

    pub fn game_build(&self) -> u64 {
        self.game_build
    }

    fn try_parse_segment<Segment>(segment_text: &str) -> Result<Segment, VersionError>
    where
        Segment: FromStr<Err = ParseIntError>,
    {
        let segment_outcome = segment_text.parse();
        match segment_outcome {
            Ok(_) if segment_text.starts_with('+') => Err(VersionError::Sign {
                segment_text: String::from(segment_text),
            }),
            Ok(segment) => Ok(segment),
            Err(error) => Err(VersionError::Segment {
                segment_text: String::from(segment_text),
                error,
            }),
        }
    }
}

impl FromStr for Version {
    type Err = VersionError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let segments = Vec::from_iter(text.split('.'));
        let [major_text, minor_text, patch_text, build_text] = segments[..] else {
            let segment_count = segments.len();
            return Err(VersionError::SegmentCount { segment_count });
        };
        let major_version = Self::try_parse_segment(major_text)?;
        let minor_version = Self::try_parse_segment(minor_text)?;
        let patch = Self::try_parse_segment(patch_text)?;
        let game_build = Self::try_parse_segment(build_text)?;
        Ok(Self {
            major_version,
            minor_version,
            patch,
            game_build,
        })
    }
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            major_version,
            minor_version,
            patch,
            game_build,
        } = self;
        write!(
            formatter,
            "{major_version}.{minor_version}.{patch}.{game_build}"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_supported_version_reads_as_its_text() {
        let supported_version = Version::SUPPORTED_VERSION;

        let text = supported_version.to_string();

        assert_eq!(text, Version::SUPPORTED_VERSION_TEXT);
        assert_eq!(text.parse(), Ok(supported_version));
    }

    #[test]
    fn a_version_contains_the_segments_of_its_text() {
        let text = "1.35.0.14481";

        let version: Version = text.parse().unwrap();

        assert_eq!(version.major_version(), 1);
        assert_eq!(version.minor_version(), 35);
        assert_eq!(version.patch(), 0);
        assert_eq!(version.game_build(), 14481);
    }

    #[test]
    fn versions_are_equal_only_where_every_segment_is() {
        let texts = ["2.0.4.23745", "2.0.4.23745", "2.0.4.23746"];

        let versions = texts.map(|text| text.parse::<Version>().unwrap());

        let [version, equal_version, next_version] = versions;
        assert_eq!(version, equal_version);
        assert_ne!(version, next_version);
        assert!(version < next_version);
    }

    #[test]
    fn a_text_without_four_segments_is_an_error() {
        let texts = ["", "2.0.4", "2.0.4.23745.1"];

        let errors = texts.map(|text| text.parse::<Version>().unwrap_err());

        let expectation = [1, 3, 5]
            .map(|segment_count| VersionError::SegmentCount { segment_count });
        assert_eq!(errors, expectation);
    }

    #[test]
    fn a_segment_that_is_no_decimal_count_is_an_error() {
        let texts = ["x.0.4.23745", "2.x.4.23745", "2.0.x.23745", "2.0.4.x"];

        let errors = texts.map(|text| text.parse::<Version>().unwrap_err());

        let error = "x".parse::<u32>().unwrap_err();
        let expectation = VersionError::Segment {
            segment_text: String::from("x"),
            error,
        };
        assert!(
            errors
                .iter()
                .all(|version_error| *version_error == expectation)
        );
    }

    #[test]
    fn a_segment_with_a_sign_is_an_error() {
        let text = "2.0.4.+23745";

        let error = text.parse::<Version>().unwrap_err();

        let segment_text = String::from("+23745");
        assert_eq!(error, VersionError::Sign { segment_text });
    }

    #[test]
    fn a_version_survives_its_serialization() {
        let version = Version::SUPPORTED_VERSION;

        let json = serde_json::to_string(&version).unwrap();

        let expectation = r#"{"major":3,"minor":0,"patch":1,"build":24371}"#;
        let version_copy: Version = serde_json::from_str(&json).unwrap();
        assert_eq!(json, expectation);
        assert_eq!(version_copy, version);
    }
}
