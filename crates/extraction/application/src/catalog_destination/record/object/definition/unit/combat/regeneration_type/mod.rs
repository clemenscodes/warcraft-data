use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::objects::object::definition::unit::combat;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum RegenerationType {
    #[default]
    AnyTime,
    Night,
    Blight,
    Absence,
}

impl Layer for RegenerationType {
    type Layer = ApplicationLayer;
}

impl From<combat::RegenerationType> for RegenerationType {
    fn from(regeneration_type: combat::RegenerationType) -> Self {
        match regeneration_type {
            combat::RegenerationType::AnyTime => Self::AnyTime,
            combat::RegenerationType::Night => Self::Night,
            combat::RegenerationType::Blight => Self::Blight,
            combat::RegenerationType::Absence => Self::Absence,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_regeneration_type_of_the_core_has_its_counterpart() {
        let regeneration_types = [
            combat::RegenerationType::AnyTime,
            combat::RegenerationType::Night,
            combat::RegenerationType::Blight,
            combat::RegenerationType::Absence,
        ];

        let counterparts = regeneration_types.map(RegenerationType::from);

        assert_eq!(
            counterparts,
            [
                RegenerationType::AnyTime,
                RegenerationType::Night,
                RegenerationType::Blight,
                RegenerationType::Absence,
            ]
        );
    }
}
