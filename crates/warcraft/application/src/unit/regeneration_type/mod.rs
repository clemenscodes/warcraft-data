use domain_driven_design_application::layer::{ApplicationLayer, Layer};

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

impl From<RegenerationType> for warcraft_core_unit::RegenerationType {
    fn from(regeneration_type: RegenerationType) -> Self {
        match regeneration_type {
            RegenerationType::AnyTime => Self::AnyTime,
            RegenerationType::Night => Self::Night,
            RegenerationType::Blight => Self::Blight,
            RegenerationType::Absence => Self::Absence,
        }
    }
}

impl From<warcraft_core_unit::RegenerationType> for RegenerationType {
    fn from(regeneration_type: warcraft_core_unit::RegenerationType) -> Self {
        match regeneration_type {
            warcraft_core_unit::RegenerationType::AnyTime => Self::AnyTime,
            warcraft_core_unit::RegenerationType::Night => Self::Night,
            warcraft_core_unit::RegenerationType::Blight => Self::Blight,
            warcraft_core_unit::RegenerationType::Absence => Self::Absence,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_regeneration_type_is_translated_into_its_counterpart_of_the_core() {
        let regeneration_types = [
            RegenerationType::AnyTime,
            RegenerationType::Night,
            RegenerationType::Blight,
            RegenerationType::Absence,
        ];

        let counterparts = regeneration_types.map(warcraft_core_unit::RegenerationType::from);

        let expectation = [
            warcraft_core_unit::RegenerationType::AnyTime,
            warcraft_core_unit::RegenerationType::Night,
            warcraft_core_unit::RegenerationType::Blight,
            warcraft_core_unit::RegenerationType::Absence,
        ];
        assert_eq!(counterparts, expectation);
        assert_eq!(counterparts.map(RegenerationType::from), regeneration_types);
    }
}
