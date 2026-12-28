use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::objects::object::definition::unit::hero::primary_attribute;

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

impl From<primary_attribute::PrimaryAttribute> for PrimaryAttribute {
    fn from(primary_attribute: primary_attribute::PrimaryAttribute) -> Self {
        match primary_attribute {
            primary_attribute::PrimaryAttribute::Strength => Self::Strength,
            primary_attribute::PrimaryAttribute::Agility => Self::Agility,
            primary_attribute::PrimaryAttribute::Intelligence => Self::Intelligence,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_primary_attribute_of_the_core_has_its_counterpart() {
        let primary_attributes = [
            primary_attribute::PrimaryAttribute::Strength,
            primary_attribute::PrimaryAttribute::Agility,
            primary_attribute::PrimaryAttribute::Intelligence,
        ];

        let counterparts = primary_attributes.map(PrimaryAttribute::from);

        assert_eq!(
            counterparts,
            [
                PrimaryAttribute::Strength,
                PrimaryAttribute::Agility,
                PrimaryAttribute::Intelligence,
            ]
        );
    }
}
