use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum AggregationError {
    UnitAbsence,
    ItemAbsence,
    AbilityAbsence,
    ConstantAbsence,
}

impl Layer for AggregationError {
    type Layer = ApplicationLayer;
}

impl From<extraction_core_aggregation::AggregationError> for AggregationError {
    fn from(error: extraction_core_aggregation::AggregationError) -> Self {
        match error {
            extraction_core_aggregation::AggregationError::UnitAbsence => Self::UnitAbsence,
            extraction_core_aggregation::AggregationError::ItemAbsence => Self::ItemAbsence,
            extraction_core_aggregation::AggregationError::AbilityAbsence => Self::AbilityAbsence,
            extraction_core_aggregation::AggregationError::ConstantAbsence => Self::ConstantAbsence,
        }
    }
}

impl From<AggregationError> for extraction_core_aggregation::AggregationError {
    fn from(error: AggregationError) -> Self {
        match error {
            AggregationError::UnitAbsence => Self::UnitAbsence,
            AggregationError::ItemAbsence => Self::ItemAbsence,
            AggregationError::AbilityAbsence => Self::AbilityAbsence,
            AggregationError::ConstantAbsence => Self::ConstantAbsence,
        }
    }
}

impl fmt::Display for AggregationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let error = extraction_core_aggregation::AggregationError::from(*self);
        fmt::Display::fmt(&error, formatter)
    }
}

impl core::error::Error for AggregationError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_reads_as_the_error_of_the_core() {
        let content_errors = [
            extraction_core_aggregation::AggregationError::UnitAbsence,
            extraction_core_aggregation::AggregationError::ItemAbsence,
            extraction_core_aggregation::AggregationError::AbilityAbsence,
            extraction_core_aggregation::AggregationError::ConstantAbsence,
        ];

        let errors = content_errors.map(AggregationError::from);

        let expectation = [
            AggregationError::UnitAbsence,
            AggregationError::ItemAbsence,
            AggregationError::AbilityAbsence,
            AggregationError::ConstantAbsence,
        ];
        assert_eq!(errors, expectation);
        let texts = errors.map(|error| error.to_string());
        assert_eq!(texts, content_errors.map(|error| error.to_string()));
    }
}
