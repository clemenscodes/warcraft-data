use crate::cross_unit_report::CrossUnitCollisionReport;
use crate::unit_report::UnitCollisionReport;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct CollisionSummary {
    group_count: usize,
    position_count: usize,
    hotkey_count: usize,
}

impl Layer for CollisionSummary {
    type Layer = DomainLayer;
}

impl ReadModel for CollisionSummary {}

impl From<(&CrossUnitCollisionReport, &UnitCollisionReport)> for CollisionSummary {
    fn from(
        (cross_unit_report, unit_report): (&CrossUnitCollisionReport, &UnitCollisionReport),
    ) -> Self {
        let units = unit_report.units().iter();
        let position_count = units
            .clone()
            .map(|unit_collisions| unit_collisions.position_collisions().len())
            .sum();
        let hotkey_count = units
            .map(|unit_collisions| unit_collisions.hotkey_collisions().len())
            .sum();
        Self {
            group_count: cross_unit_report.position_groups().len(),
            position_count,
            hotkey_count,
        }
    }
}

impl CollisionSummary {
    pub fn group_count(&self) -> usize {
        self.group_count
    }

    pub fn position_count(&self) -> usize {
        self.position_count
    }

    pub fn hotkey_count(&self) -> usize {
        self.hotkey_count
    }

    pub fn count_collisions(&self) -> usize {
        self.group_count + self.position_count + self.hotkey_count
    }

    pub fn has_collision(&self) -> bool {
        self.count_collisions() > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cross_unit_report::tests::fixture::cross_unit_report_factory;
    use crate::unit_report::tests::fixture::unit_report_factory;
    use keybind_core_identity::ObjectIdentity;

    #[test]
    fn a_summary_counts_the_collisions_of_both_reports() {
        let group_text = "[Adef]\nButtonpos=0,2\n[Abat]\nButtonpos=0,2\n";
        let cross_unit_report = cross_unit_report_factory(group_text);
        let hero_text = "[AHhb]\nButtonpos=0,2\n[AHds]\nButtonpos=0,2\n";
        let unit_report = unit_report_factory(hero_text).select_unit(ObjectIdentity::new("Hpal"));

        let collision_summary = CollisionSummary::from((&cross_unit_report, &unit_report));

        assert_eq!(collision_summary.group_count(), 1);
        assert_eq!(collision_summary.position_count(), 1);
        assert_eq!(collision_summary.hotkey_count(), 1);
        assert_eq!(collision_summary.count_collisions(), 3);
        assert!(collision_summary.has_collision());
    }

    #[test]
    fn a_summary_of_empty_reports_has_no_collision() {
        let cross_unit_report = CrossUnitCollisionReport::default();
        let unit_report = UnitCollisionReport::default();

        let collision_summary = CollisionSummary::from((&cross_unit_report, &unit_report));

        assert_eq!(collision_summary, CollisionSummary::default());
        assert!(!collision_summary.has_collision());
    }
}
