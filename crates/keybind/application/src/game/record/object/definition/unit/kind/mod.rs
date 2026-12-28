use domain_driven_design_application::layer::{ApplicationLayer, Layer};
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

impl From<UnitKind> for keybind_core_unit::UnitKind {
    fn from(kind: UnitKind) -> Self {
        match kind {
            UnitKind::Soldier => Self::Soldier,
            UnitKind::Worker => Self::Worker,
            UnitKind::Hero => Self::Hero,
            UnitKind::Structure => Self::Structure,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_is_the_kind_of_the_core() {
        let kinds = [
            UnitKind::Soldier,
            UnitKind::Worker,
            UnitKind::Hero,
            UnitKind::Structure,
        ];

        let core_kinds = kinds.map(keybind_core_unit::UnitKind::from);

        assert_eq!(
            core_kinds,
            [
                keybind_core_unit::UnitKind::Soldier,
                keybind_core_unit::UnitKind::Worker,
                keybind_core_unit::UnitKind::Hero,
                keybind_core_unit::UnitKind::Structure
            ]
        );
    }
}
