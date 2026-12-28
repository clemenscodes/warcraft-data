use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::objects::object::definition::unit;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum UnitMode {
    #[default]
    Melee,
    Campaign,
}

impl Layer for UnitMode {
    type Layer = ApplicationLayer;
}

impl From<unit::UnitMode> for UnitMode {
    fn from(unit_mode: unit::UnitMode) -> Self {
        match unit_mode {
            unit::UnitMode::Melee => Self::Melee,
            unit::UnitMode::Campaign => Self::Campaign,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_unit_mode_of_the_core_has_its_counterpart() {
        let unit_modes = [unit::UnitMode::Melee, unit::UnitMode::Campaign];

        let counterparts = unit_modes.map(UnitMode::from);

        assert_eq!(counterparts, [UnitMode::Melee, UnitMode::Campaign,]);
    }
}
