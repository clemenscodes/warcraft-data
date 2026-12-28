use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::objects::object::definition::unit;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum UnitSpecialty {
    Specialty,
    #[default]
    Standard,
}

impl Layer for UnitSpecialty {
    type Layer = ApplicationLayer;
}

impl From<unit::UnitSpecialty> for UnitSpecialty {
    fn from(unit_specialty: unit::UnitSpecialty) -> Self {
        match unit_specialty {
            unit::UnitSpecialty::Specialty => Self::Specialty,
            unit::UnitSpecialty::Standard => Self::Standard,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_unit_specialty_of_the_core_has_its_counterpart() {
        let unit_specialties = [
            unit::UnitSpecialty::Specialty,
            unit::UnitSpecialty::Standard,
        ];

        let counterparts = unit_specialties.map(UnitSpecialty::from);

        assert_eq!(
            counterparts,
            [UnitSpecialty::Specialty, UnitSpecialty::Standard,]
        );
    }
}
