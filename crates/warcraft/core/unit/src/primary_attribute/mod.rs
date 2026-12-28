use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum PrimaryAttribute {
    #[default]
    Strength,
    Agility,
    Intelligence,
}

impl Layer for PrimaryAttribute {
    type Layer = DomainLayer;
}

impl ValueObject for PrimaryAttribute {}

impl fmt::Display for PrimaryAttribute {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Strength => "Strength",
            Self::Agility => "Agility",
            Self::Intelligence => "Intelligence",
        };
        formatter.write_str(label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn an_attribute_reads_as_its_full_name() {
        let primary_attributes = [
            PrimaryAttribute::Strength,
            PrimaryAttribute::Agility,
            PrimaryAttribute::Intelligence,
        ];

        let labels = primary_attributes.map(|primary_attribute| primary_attribute.to_string());

        assert_eq!(labels, ["Strength", "Agility", "Intelligence"]);
    }
}
