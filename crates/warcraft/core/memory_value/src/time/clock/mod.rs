pub mod error;

use crate::time::Time;
use crate::time::second::Seconds;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use error::ClockError;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::num::ParseIntError;
use std::str::FromStr;

const SECONDS_PER_HOUR: u32 = 3600;
const SECONDS_PER_MINUTE: u32 = 60;

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Deserialize, Serialize,
)]
#[serde(try_from = "String", into = "String")]
pub struct ClockTime {
    seconds: Seconds,
}

impl Layer for ClockTime {
    type Layer = DomainLayer;
}

impl ValueObject for ClockTime {}

impl From<Time> for ClockTime {
    fn from(time: Time) -> Self {
        let seconds = Seconds::from(time);
        Self { seconds }
    }
}

impl From<ClockTime> for Time {
    fn from(clock_time: ClockTime) -> Self {
        Self::from(clock_time.seconds)
    }
}

impl TryFrom<String> for ClockTime {
    type Error = ClockError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<ClockTime> for String {
    fn from(clock_time: ClockTime) -> Self {
        clock_time.to_string()
    }
}

impl fmt::Display for ClockTime {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let second_count = self.seconds.count();
        let hours = second_count / SECONDS_PER_HOUR;
        let minutes = second_count % SECONDS_PER_HOUR / SECONDS_PER_MINUTE;
        let seconds = second_count % SECONDS_PER_MINUTE;
        write!(formatter, "{hours:02}:{minutes:02}:{seconds:02}")
    }
}

impl FromStr for ClockTime {
    type Err = ClockError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let segment_outcome: Result<Vec<u32>, ParseIntError> = text
            .split(':')
            .map(u32::from_str)
            .collect();
        let segments = segment_outcome.map_err(|error| ClockError::Segment { error })?;
        let [hours, minutes, seconds] = segments[..] else {
            let segment_count = segments.len();
            return Err(ClockError::SegmentCount { segment_count });
        };
        let hour_seconds = u64::from(hours) * u64::from(SECONDS_PER_HOUR);
        let minute_seconds = u64::from(minutes) * u64::from(SECONDS_PER_MINUTE);
        let second_count = hour_seconds + minute_seconds + u64::from(seconds);
        let greatest_time = Time::from(u32::MAX);
        let greatest_seconds = Seconds::from(greatest_time);
        match u32::try_from(second_count) {
            Ok(count) if count <= greatest_seconds.count() => {
                let seconds = Seconds::from(count);
                Ok(Self { seconds })
            }
            Ok(_) | Err(_) => Err(ClockError::Overflow { second_count }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clock_reads_as_hours_minutes_and_seconds() {
        let times = [3661000, 59999, u32::MAX].map(Time::from);

        let texts = times.map(|time| ClockTime::from(time).to_string());

        assert_eq!(texts, ["01:01:01", "00:00:59", "1193:02:47"]);
    }

    #[test]
    fn a_text_becomes_the_time_of_its_clock() {
        let texts = ["01:01:01", "1193:02:47", "0:90:0"];

        let clock_times = texts.map(|text| text.parse::<ClockTime>().unwrap());

        let milliseconds = clock_times.map(|clock_time| Time::from(clock_time).milliseconds());
        assert_eq!(milliseconds, [3661000, 4294967000, 5400000]);
    }

    #[test]
    fn a_text_without_three_segments_is_an_error() {
        let text = "01:01";

        let error = text.parse::<ClockTime>().unwrap_err();

        assert_eq!(error, ClockError::SegmentCount { segment_count: 2 });
    }

    #[test]
    fn a_segment_that_is_no_count_is_an_error() {
        let text = "01:x:01";

        let clock_error = text.parse::<ClockTime>().unwrap_err();

        let error = "x".parse::<u32>().unwrap_err();
        assert_eq!(clock_error, ClockError::Segment { error });
    }

    #[test]
    fn a_clock_beyond_the_greatest_time_is_an_error() {
        let texts = ["1193:02:48", "4294967295:00:00"];

        let errors = texts.map(|text| text.parse::<ClockTime>().unwrap_err());

        let expectation = [4294968, 15461882262000]
            .map(|second_count| ClockError::Overflow { second_count });
        assert_eq!(errors, expectation);
    }
}
