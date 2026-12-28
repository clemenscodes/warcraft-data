mod catalog_grids;
mod command_grid;
mod replacement;
mod role;
mod slot_name;
mod unit_grids;

use crate::coordinate::Coordinate;
use crate::slot::SlotIdentity;
pub use catalog_grids::CatalogGrids;
pub use command_grid::CommandGrid;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
pub use replacement::ReplacementUnits;
pub use role::GridRole;
pub use slot_name::SlotName;
pub use unit_grids::UnitGrids;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct CommandCard {
    content: keybind_core_slot::CommandCard,
}

impl Layer for CommandCard {
    type Layer = ApplicationLayer;
}

impl ReadModel for CommandCard {}

impl From<keybind_core_slot::CommandCard> for CommandCard {
    fn from(content: keybind_core_slot::CommandCard) -> Self {
        Self { content }
    }
}

impl CommandCard {
    pub fn maybe_slot(&self, coordinate: Coordinate) -> Option<SlotIdentity> {
        let core_coordinate = keybind_core_grid::Coordinate::from(coordinate);
        let slot_identity = self.content.maybe_slot(core_coordinate);
        slot_identity.map(SlotIdentity::from)
    }

    pub fn slot_identities(&self) -> impl Iterator<Item = SlotIdentity> {
        self.content.slot_identities().map(SlotIdentity::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::tests::fixture::catalog_factory;
    use crate::identity::ObjectIdentity;

    #[test]
    fn a_cell_of_a_command_card_has_its_slot() {
        let catalog = catalog_factory();
        let unit_grids = UnitGrids::from((&catalog, ObjectIdentity::new("Hpal")));
        let command_card = unit_grids.maybe_command_card(GridRole::MainCommand);
        let coordinate = Coordinate::default();

        let slot_identity = command_card.unwrap().maybe_slot(coordinate);

        let mut slot_identities = command_card.unwrap().slot_identities();
        assert!(slot_identity.is_some());
        assert_eq!(slot_identities.next(), slot_identity);
    }
}
