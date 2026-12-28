use crate::unit::UnitMode;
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

impl From<UnitKind> for warcraft_core_unit::UnitKind {
    fn from(unit_kind: UnitKind) -> Self {
        match unit_kind {
            UnitKind::Soldier => Self::Soldier,
            UnitKind::Worker => Self::Worker,
            UnitKind::Hero => Self::Hero,
            UnitKind::Structure => Self::Structure,
        }
    }
}

impl From<warcraft_core_unit::UnitKind> for UnitKind {
    fn from(unit_kind: warcraft_core_unit::UnitKind) -> Self {
        match unit_kind {
            warcraft_core_unit::UnitKind::Soldier => Self::Soldier,
            warcraft_core_unit::UnitKind::Worker => Self::Worker,
            warcraft_core_unit::UnitKind::Hero => Self::Hero,
            warcraft_core_unit::UnitKind::Structure => Self::Structure,
        }
    }
}

impl UnitKind {
    pub fn category_label(&self) -> &'static str {
        warcraft_core_unit::UnitKind::from(*self).category_label()
    }

    pub(crate) fn category_priority(&self) -> u8 {
        warcraft_core_unit::UnitKind::from(*self).category_priority()
    }

    pub(crate) fn compute_search_priority(&self, mode: UnitMode) -> u8 {
        let unit_mode = warcraft_core_unit::UnitMode::from(mode);
        warcraft_core_unit::UnitKind::from(*self).compute_search_priority(unit_mode)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_unit_kind_is_translated_into_its_counterpart_of_the_core() {
        let unit_kinds = [
            UnitKind::Soldier,
            UnitKind::Worker,
            UnitKind::Hero,
            UnitKind::Structure,
        ];

        let counterparts = unit_kinds.map(warcraft_core_unit::UnitKind::from);

        let expectation = [
            warcraft_core_unit::UnitKind::Soldier,
            warcraft_core_unit::UnitKind::Worker,
            warcraft_core_unit::UnitKind::Hero,
            warcraft_core_unit::UnitKind::Structure,
        ];
        assert_eq!(counterparts, expectation);
        assert_eq!(counterparts.map(UnitKind::from), unit_kinds);
    }

    #[test]
    fn a_kind_has_the_label_of_its_category() {
        let kinds = [UnitKind::Hero, UnitKind::Structure];

        let labels = kinds.map(|kind| kind.category_label());

        assert_eq!(labels, ["Heroes", "Buildings"]);
    }
}
