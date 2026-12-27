use crate::time::Time;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct ReadableDuration {
    time: Time,
}

impl Layer for ReadableDuration {
    type Layer = DomainLayer;
}

impl ValueObject for ReadableDuration {}

impl From<Time> for ReadableDuration {
    fn from(time: Time) -> Self {
        Self { time }
    }
}

impl fmt::Display for ReadableDuration {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let milliseconds = self.time.milliseconds();
        let hours = milliseconds / 3600000;
        let minutes = milliseconds % 3600000 / 60000;
        let seconds = milliseconds % 60000 / 1000;
        let thousandths = milliseconds % 1000;
        match milliseconds {
            0..1000 => write!(formatter, "{milliseconds}ms"),
            1000..60000 => write!(formatter, "{seconds}.{thousandths:03}s"),
            60000..3600000 => write!(formatter, "{minutes:02}:{seconds:02}"),
            3600000.. => write!(formatter, "{hours:02}:{minutes:02}:{seconds:02}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_duration_reads_in_the_unit_that_fits_it() {
        let times = [
            0, 500, 999, 1000, 12345, 59999, 90000, 3599999, 3600000, 3661000,
        ];

        let texts = times
            .map(Time::from)
            .map(|time| ReadableDuration::from(time).to_string());

        let expectation = [
            "0ms", "500ms", "999ms", "1.000s", "12.345s", "59.999s", "01:30", "59:59", "01:00:00",
            "01:01:01",
        ];
        assert_eq!(texts, expectation);
    }
}
