pub mod cross_unit_report;
pub mod unit_report;

use crate::collision::cross_unit_report::CrossUnitCollisionReport;
use crate::collision::unit_report::UnitCollisionReport;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct CollisionSummary {
    content: keybind_core_collision::CollisionSummary,
}

impl Layer for CollisionSummary {
    type Layer = ApplicationLayer;
}

impl ReadModel for CollisionSummary {}

impl From<(&CrossUnitCollisionReport, &UnitCollisionReport)> for CollisionSummary {
    fn from(
        (cross_unit_report, unit_report): (&CrossUnitCollisionReport, &UnitCollisionReport),
    ) -> Self {
        let core_reports = (cross_unit_report.content(), unit_report.content());
        Self {
            content: keybind_core_collision::CollisionSummary::from(core_reports),
        }
    }
}

impl CollisionSummary {
    pub fn group_count(&self) -> usize {
        self.content.group_count()
    }

    pub fn position_count(&self) -> usize {
        self.content.position_count()
    }

    pub fn hotkey_count(&self) -> usize {
        self.content.hotkey_count()
    }

    pub fn count_collisions(&self) -> usize {
        self.content.count_collisions()
    }

    pub fn has_collision(&self) -> bool {
        self.content.has_collision()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::cross_unit_report::tests::fixture::cross_unit_report_factory;
    use crate::collision::unit_report::tests::fixture::unit_report_factory;

    #[test]
    fn a_summary_counts_the_collisions_of_both_reports() {
        let group_text = "[Adef]\nButtonpos=0,2\n[Abat]\nButtonpos=0,2\n";
        let hero_text = "[AHhb]\nButtonpos=0,2\n[AHds]\nButtonpos=0,2\n";
        let cross_unit_report = cross_unit_report_factory(group_text);
        let unit_report = unit_report_factory(hero_text);

        let collision_summary = CollisionSummary::from((&cross_unit_report, &unit_report));

        assert_eq!(collision_summary.group_count(), 1);
        assert_eq!(collision_summary.position_count(), 1);
        assert_eq!(collision_summary.hotkey_count(), 1);
        assert_eq!(collision_summary.count_collisions(), 3);
        assert!(collision_summary.has_collision());
    }
}
