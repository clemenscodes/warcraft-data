mod hotkey_collision;
mod position_collision;
mod unit_collisions;

use crate::catalog::Catalog;
use crate::command_card::CatalogGrids;
use crate::custom_keys::CustomKeys;
use crate::identity::ObjectIdentity;
use crate::layout::GridLayout;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
pub use hotkey_collision::HotkeyCollision;
pub use position_collision::PositionCollision;
use std::fmt;
pub use unit_collisions::UnitCollisions;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct UnitCollisionReport {
    content: keybind_core_collision::unit_report::UnitCollisionReport,
    units: Vec<UnitCollisions>,
}

impl Layer for UnitCollisionReport {
    type Layer = ApplicationLayer;
}

impl ReadModel for UnitCollisionReport {}

impl From<keybind_core_collision::unit_report::UnitCollisionReport> for UnitCollisionReport {
    fn from(content: keybind_core_collision::unit_report::UnitCollisionReport) -> Self {
        let units = content.units().iter().map(UnitCollisions::from).collect();
        Self { content, units }
    }
}

impl From<(&Catalog, &CatalogGrids, &CustomKeys, &GridLayout)> for UnitCollisionReport {
    fn from(
        (catalog, catalog_grids, custom_keys, grid_layout): (
            &Catalog,
            &CatalogGrids,
            &CustomKeys,
            &GridLayout,
        ),
    ) -> Self {
        let core_layout = keybind_core_layout::GridLayout::from(*grid_layout);
        Self::from(
            keybind_core_collision::unit_report::UnitCollisionReport::from((
                catalog.content(),
                catalog_grids.content(),
                custom_keys.content(),
                &core_layout,
            )),
        )
    }
}

impl UnitCollisionReport {
    pub fn units(&self) -> &[UnitCollisions] {
        &self.units
    }

    pub fn has_collision(&self) -> bool {
        self.content.has_collision()
    }

    pub fn select_unit(&self, unit_identity: ObjectIdentity) -> Self {
        let core_identity = keybind_core_identity::ObjectIdentity::from(unit_identity);
        Self::from(self.content.select_unit(core_identity))
    }

    pub(crate) fn content(&self) -> &keybind_core_collision::unit_report::UnitCollisionReport {
        &self.content
    }
}

impl fmt::Display for UnitCollisionReport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.content)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::command_card::GridRole;

    pub(crate) mod fixture {
        use super::*;
        use crate::catalog::tests::fixture::catalog_factory;

        pub(crate) fn unit_report_factory(text: &str) -> UnitCollisionReport {
            let catalog = catalog_factory();
            let catalog_grids = CatalogGrids::from(&catalog);
            let custom_keys = CustomKeys::from((&catalog, text));
            let grid_layout = GridLayout::default();
            let unit_report = UnitCollisionReport::from((
                &catalog,
                &catalog_grids,
                &custom_keys,
                &grid_layout,
            ));
            unit_report.select_unit(ObjectIdentity::new("Hpal"))
        }
    }

    #[test]
    fn abilities_with_a_shared_position_share_the_letter_of_its_cell() {
        let text = "[AHhb]\nButtonpos=0,2\n[AHds]\nButtonpos=0,2\n";

        let unit_report = fixture::unit_report_factory(text);

        let expectation = "Paladin (Hpal):\n  position (0,2) MainCommand  AHhb, AHds\n  hotkey Z MainCommand  AHhb, AHds\n";
        let unit_collisions = &unit_report.units()[0];
        let position_collision = &unit_collisions.position_collisions()[0];
        let hotkey_collision = &unit_collisions.hotkey_collisions()[0];
        assert!(unit_report.has_collision());
        assert_eq!(unit_report.to_string(), expectation);
        assert_eq!(unit_collisions.unit_name(), "Paladin");
        assert_eq!(unit_collisions.unit_identity(), ObjectIdentity::new("Hpal"));
        assert_eq!(position_collision.grid_role(), GridRole::MainCommand);
        assert_eq!(position_collision.coordinate().to_string(), "0,2");
        assert_eq!(position_collision.slot_identities().len(), 2);
        assert_eq!(hotkey_collision.grid_role(), GridRole::MainCommand);
        assert_eq!(hotkey_collision.coordinate().to_string(), "0,2");
        assert_eq!(hotkey_collision.letter().to_string(), "Z");
        assert_eq!(hotkey_collision.slot_identities().len(), 2);
    }
}
