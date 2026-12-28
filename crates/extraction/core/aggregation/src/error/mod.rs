use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum AggregationError {
    UnitAbsence,
    ItemAbsence,
    AbilityAbsence,
    ConstantAbsence,
}

impl Layer for AggregationError {
    type Layer = DomainLayer;
}

impl ValueObject for AggregationError {}

impl fmt::Display for AggregationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (object_name, source) = match self {
            Self::UnitAbsence => ("unit", "unitbalance.slk and the English texts of the units"),
            Self::ItemAbsence => ("item", "itemdata.slk and the English texts of the items"),
            Self::AbilityAbsence => (
                "ability",
                "abilitydata.slk and the English texts of the abilities",
            ),
            Self::ConstantAbsence => ("constant of the gameplay", "miscgame.txt"),
        };
        write!(
            formatter,
            "the game contains no {object_name}: {source} may be missing from the installation"
        )
    }
}

impl core::error::Error for AggregationError {}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn every_error_names_the_content_and_its_files() {
        let errors = [
            AggregationError::UnitAbsence,
            AggregationError::ItemAbsence,
            AggregationError::AbilityAbsence,
            AggregationError::ConstantAbsence,
        ];

        let texts = errors.map(|error| error.to_string());

        let expectation = [
            "the game contains no unit: unitbalance.slk and the English texts of the units may be \
             missing from the installation",
            "the game contains no item: itemdata.slk and the English texts of the items may be \
             missing from the installation",
            "the game contains no ability: abilitydata.slk and the English texts of the abilities \
             may be missing from the installation",
            "the game contains no constant of the gameplay: miscgame.txt may be missing from the \
             installation",
        ];
        assert_eq!(texts, expectation);
    }
}
