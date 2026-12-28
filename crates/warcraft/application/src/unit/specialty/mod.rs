use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum UnitSpecialty {
    Specialty,
    #[default]
    Standard,
}

impl Layer for UnitSpecialty {
    type Layer = ApplicationLayer;
}

impl From<UnitSpecialty> for warcraft_core_unit::UnitSpecialty {
    fn from(unit_specialty: UnitSpecialty) -> Self {
        match unit_specialty {
            UnitSpecialty::Specialty => Self::Specialty,
            UnitSpecialty::Standard => Self::Standard,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_unit_specialty_is_translated_into_its_counterpart_of_the_core() {
        let unit_specialties = [UnitSpecialty::Specialty, UnitSpecialty::Standard];

        let counterparts = unit_specialties.map(warcraft_core_unit::UnitSpecialty::from);

        let expectation = [
            warcraft_core_unit::UnitSpecialty::Specialty,
            warcraft_core_unit::UnitSpecialty::Standard,
        ];
        assert_eq!(counterparts, expectation);
    }
}
