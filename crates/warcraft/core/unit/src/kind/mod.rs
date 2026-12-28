use crate::mode::UnitMode;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum UnitKind {
    #[default]
    Soldier,
    Worker,
    Hero,
    Structure,
}

impl Layer for UnitKind {
    type Layer = DomainLayer;
}

impl ValueObject for UnitKind {}

impl UnitKind {
    pub fn category_label(&self) -> &'static str {
        match self {
            Self::Hero => "Heroes",
            Self::Soldier => "Units",
            Self::Worker => "Workers",
            Self::Structure => "Buildings",
        }
    }

    pub fn category_priority(&self) -> u8 {
        match self {
            Self::Hero => 0,
            Self::Structure => 1,
            Self::Worker => 2,
            Self::Soldier => 3,
        }
    }

    pub fn compute_search_priority(&self, mode: UnitMode) -> u8 {
        let category_priority = self.category_priority();
        match mode {
            UnitMode::Melee => category_priority,
            UnitMode::Campaign => category_priority + 4,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod fixture {
        use super::UnitKind;

        pub const UNIT_KINDS: [UnitKind; 4] = [
            UnitKind::Hero,
            UnitKind::Structure,
            UnitKind::Worker,
            UnitKind::Soldier,
        ];
    }

    #[test]
    fn every_kind_has_the_label_of_its_category() {
        let labels = fixture::UNIT_KINDS.map(|kind| kind.category_label());

        assert_eq!(labels, ["Heroes", "Buildings", "Workers", "Units"]);
    }

    #[test]
    fn the_categories_are_in_the_order_of_their_priorities() {
        let category_priorities = fixture::UNIT_KINDS.map(|kind| kind.category_priority());

        assert_eq!(category_priorities, [0, 1, 2, 3]);
    }

    #[test]
    fn a_search_shows_every_unit_of_the_campaign_after_every_melee_unit() {
        let modes = [UnitMode::Melee, UnitMode::Campaign];

        let [melee, campaign] = modes
            .map(|mode| fixture::UNIT_KINDS.map(|kind| kind.compute_search_priority(mode)));

        assert_eq!(melee, [0, 1, 2, 3]);
        assert_eq!(campaign, [4, 5, 6, 7]);
    }
}
