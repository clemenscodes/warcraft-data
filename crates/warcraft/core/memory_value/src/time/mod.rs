pub mod clock;
pub mod duration;
pub mod second;

use crate::block::MemoryBlock;
use crate::integer::Integer;
use crate::quotation::Quotation;
use clock::ClockTime;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use second::Seconds;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::ops::{Add, Sub};

const MILLISECONDS_PER_SECOND: u32 = 1000;

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Deserialize, Serialize,
)]
#[serde(from = "ClockTime", into = "ClockTime")]
pub struct Time {
    milliseconds: Integer,
}

impl Layer for Time {
    type Layer = DomainLayer;
}

impl ValueObject for Time {}

impl Time {
    pub fn milliseconds(&self) -> u32 {
        self.milliseconds.integer()
    }
}

impl From<Integer> for Time {
    fn from(milliseconds: Integer) -> Self {
        Self { milliseconds }
    }
}

impl From<u32> for Time {
    fn from(milliseconds: u32) -> Self {
        let integer = Integer::from(milliseconds);
        Self::from(integer)
    }
}

impl From<[u8; 4]> for Time {
    fn from(bytes: [u8; 4]) -> Self {
        let integer = Integer::from(bytes);
        Self::from(integer)
    }
}

impl From<&[u8; 4]> for Time {
    fn from(bytes: &[u8; 4]) -> Self {
        Self::from(*bytes)
    }
}

impl From<MemoryBlock<4>> for Time {
    fn from(block: MemoryBlock<4>) -> Self {
        let integer = Integer::from(block);
        Self::from(integer)
    }
}

impl From<Seconds> for Time {
    fn from(seconds: Seconds) -> Self {
        let milliseconds = seconds.count().saturating_mul(MILLISECONDS_PER_SECOND);
        Self::from(milliseconds)
    }
}

impl From<Time> for Seconds {
    fn from(time: Time) -> Self {
        let count = time.milliseconds() / MILLISECONDS_PER_SECOND;
        Self::from(count)
    }
}

impl From<Time> for u32 {
    fn from(time: Time) -> Self {
        time.milliseconds()
    }
}

impl Add for Time {
    type Output = Self;

    fn add(self, time: Self) -> Self {
        let milliseconds = self.milliseconds().saturating_add(time.milliseconds());
        Self::from(milliseconds)
    }
}

impl Sub for Time {
    type Output = Self;

    fn sub(self, time: Self) -> Self {
        let milliseconds = self.milliseconds().saturating_sub(time.milliseconds());
        Self::from(milliseconds)
    }
}

impl fmt::Display for Time {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let clock_time = ClockTime::from(*self);
        let text = clock_time.to_string();
        let quotation = Quotation::from(text);
        write!(formatter, "{quotation}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_time_is_zero() {
        let time = Time::default();

        let milliseconds = time.milliseconds();

        assert_eq!(milliseconds, 0);
    }

    #[test]
    fn a_time_is_made_from_its_bytes() {
        let bytes = [0xD2, 0x04, 0, 0];

        let time = Time::from(&bytes);

        let block = MemoryBlock::from(bytes);
        assert_eq!(u32::from(time), 1234);
        assert_eq!(Time::from(block), time);
    }

    #[test]
    fn a_time_is_made_from_its_seconds() {
        let seconds = [5, u32::MAX].map(Seconds::from);

        let times = seconds.map(Time::from);

        assert_eq!(times.map(u32::from), [5000, u32::MAX]);
        assert_eq!(Seconds::from(times[0]), seconds[0]);
    }

    #[test]
    fn a_sum_of_times_ends_at_the_greatest_time() {
        let time = Time::from(10);
        let greatest_time = Time::from(u32::MAX - 1);

        let sum = greatest_time + time;

        assert_eq!(sum.milliseconds(), u32::MAX);
        assert!(time < sum);
    }

    #[test]
    fn a_difference_of_times_ends_at_zero() {
        let time = Time::from(100);
        let greater_time = Time::from(200);

        let milliseconds = (time - greater_time).milliseconds();

        assert_eq!(milliseconds, 0);
    }

    #[test]
    fn a_time_reads_and_serializes_as_the_quotation_of_its_clock() {
        let seconds = Seconds::from(3661);
        let time = Time::from(seconds);

        let json = serde_json::to_string(&time).unwrap();

        let time_copy: Time = serde_json::from_str(&json).unwrap();
        assert_eq!(json, r#""01:01:01""#);
        assert_eq!(time.to_string(), json);
        assert_eq!(time_copy, time);
    }

    #[test]
    fn a_text_that_is_no_clock_is_an_error() {
        let texts = [r#""01:01""#, "1"];

        let outcomes = texts.map(serde_json::from_str::<Time>);

        assert!(outcomes.iter().all(Result::is_err));
    }

    #[test]
    fn a_time_of_the_memory_has_a_fixed_layout() {
        let expectation = [4, 1];

        let layout = [size_of::<Time>(), align_of::<Time>()];

        assert_eq!(layout, expectation);
    }
}
