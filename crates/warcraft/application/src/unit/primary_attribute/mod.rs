use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum PrimaryAttribute {
    #[default]
    Strength,
    Agility,
    Intelligence,
}

impl Layer for PrimaryAttribute {
    type Layer = ApplicationLayer;
}

impl From<PrimaryAttribute> for warcraft_core_unit::PrimaryAttribute {
    fn from(primary_attribute: PrimaryAttribute) -> Self {
        match primary_attribute {
            PrimaryAttribute::Strength => Self::Strength,
            PrimaryAttribute::Agility => Self::Agility,
            PrimaryAttribute::Intelligence => Self::Intelligence,
        }
    }
}

impl From<warcraft_core_unit::PrimaryAttribute> for PrimaryAttribute {
    fn from(primary_attribute: warcraft_core_unit::PrimaryAttribute) -> Self {
        match primary_attribute {
            warcraft_core_unit::PrimaryAttribute::Strength => Self::Strength,
            warcraft_core_unit::PrimaryAttribute::Agility => Self::Agility,
            warcraft_core_unit::PrimaryAttribute::Intelligence => Self::Intelligence,
        }
    }
}

impl fmt::Display for PrimaryAttribute {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let primary_attribute = warcraft_core_unit::PrimaryAttribute::from(*self);
        fmt::Display::fmt(&primary_attribute, formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_primary_attribute_is_translated_into_its_counterpart_of_the_core() {
        let primary_attributes = [
            PrimaryAttribute::Strength,
            PrimaryAttribute::Agility,
            PrimaryAttribute::Intelligence,
        ];

        let counterparts = primary_attributes.map(warcraft_core_unit::PrimaryAttribute::from);

        let expectation = [
            warcraft_core_unit::PrimaryAttribute::Strength,
            warcraft_core_unit::PrimaryAttribute::Agility,
            warcraft_core_unit::PrimaryAttribute::Intelligence,
        ];
        assert_eq!(counterparts, expectation);
        assert_eq!(counterparts.map(PrimaryAttribute::from), primary_attributes);
    }

    #[test]
    fn an_attribute_reads_as_its_label() {
        let attribute = PrimaryAttribute::Agility;

        let label = attribute.to_string();

        assert_eq!(label, "Agility");
    }
}
