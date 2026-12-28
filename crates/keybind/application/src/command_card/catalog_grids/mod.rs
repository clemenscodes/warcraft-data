use crate::catalog::Catalog;
use crate::command_card::unit_grids::UnitGrids;
use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CatalogGrids {
    content: keybind_core_command_card::CatalogGrids,
    units: Arc<[UnitGrids]>,
}

impl Layer for CatalogGrids {
    type Layer = ApplicationLayer;
}

impl ReadModel for CatalogGrids {}

impl From<&Catalog> for CatalogGrids {
    fn from(catalog: &Catalog) -> Self {
        let content = keybind_core_command_card::CatalogGrids::from(catalog.content());
        let units = content.units().iter().map(UnitGrids::from).collect();
        Self { content, units }
    }
}

impl CatalogGrids {
    pub fn units(&self) -> &[UnitGrids] {
        &self.units
    }

    pub fn maybe_unit(&self, unit_identity: ObjectIdentity) -> Option<&UnitGrids> {
        let index = self
            .units
            .partition_point(|unit_grids| unit_grids.unit_identity() < unit_identity);
        self.units
            .get(index)
            .filter(|unit_grids| unit_grids.unit_identity() == unit_identity)
    }

    pub(crate) fn content(&self) -> &keybind_core_command_card::CatalogGrids {
        &self.content
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::tests::fixture::catalog_factory;
    use crate::command_card::GridRole;

    #[test]
    fn the_grids_of_every_unit_are_found_by_the_identity_of_the_unit() {
        let catalog = catalog_factory();
        let unit_identities = ["Hpal", "hpea", "none"].map(ObjectIdentity::new);

        let catalog_grids = CatalogGrids::from(&catalog);

        let units = unit_identities.map(|unit_identity| {
            let unit_grids = catalog_grids.maybe_unit(unit_identity);
            unit_grids.map(UnitGrids::unit_identity)
        });
        let expectation = [Some(unit_identities[0]), Some(unit_identities[1]), None];
        let hero_grids = catalog_grids.maybe_unit(unit_identities[0]).unwrap();
        let skill_tree = hero_grids.maybe_command_card(GridRole::HeroSkillTree);
        assert_eq!(units, expectation);
        assert!(
            catalog_grids
                .units()
                .is_sorted_by_key(UnitGrids::unit_identity)
        );
        assert!(skill_tree.is_some());
        assert_eq!(hero_grids, &UnitGrids::from((&catalog, unit_identities[0])));
    }
}
