use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum UnitSpecialty {
    Specialty,
    #[default]
    Standard,
}

impl Layer for UnitSpecialty {
    type Layer = DomainLayer;
}

impl ValueObject for UnitSpecialty {}

impl From<bool> for UnitSpecialty {
    fn from(flag: bool) -> Self {
        match flag {
            true => Self::Specialty,
            false => Self::Standard,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flag_makes_the_specialty_of_a_unit() {
        let flags = [true, false];

        let specialties = flags.map(UnitSpecialty::from);

        assert_eq!(
            specialties,
            [UnitSpecialty::Specialty, UnitSpecialty::Standard]
        );
    }
}
