use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::objects::object::definition::unit;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum UnitKind {
    #[default]
    Soldier,
    Worker,
    Hero,
    Structure,
}

impl Layer for UnitKind {
    type Layer = ApplicationLayer;
}

impl From<unit::UnitKind> for UnitKind {
    fn from(unit_kind: unit::UnitKind) -> Self {
        match unit_kind {
            unit::UnitKind::Soldier => Self::Soldier,
            unit::UnitKind::Worker => Self::Worker,
            unit::UnitKind::Hero => Self::Hero,
            unit::UnitKind::Structure => Self::Structure,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_unit_kind_of_the_core_has_its_counterpart() {
        let unit_kinds = [
            unit::UnitKind::Soldier,
            unit::UnitKind::Worker,
            unit::UnitKind::Hero,
            unit::UnitKind::Structure,
        ];

        let counterparts = unit_kinds.map(UnitKind::from);

        assert_eq!(
            counterparts,
            [
                UnitKind::Soldier,
                UnitKind::Worker,
                UnitKind::Hero,
                UnitKind::Structure,
            ]
        );
    }
}
