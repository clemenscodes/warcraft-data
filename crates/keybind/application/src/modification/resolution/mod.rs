use crate::catalog::Catalog;
use crate::command_card::CatalogGrids;
use crate::conflict::plan::CascadePlan;
use crate::custom_keys::CustomKeys;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ConflictResolution {
    custom_keys: CustomKeys,
    plan: CascadePlan,
}

impl Layer for ConflictResolution {
    type Layer = ApplicationLayer;
}

impl ReadModel for ConflictResolution {}

impl From<(&Catalog, &CatalogGrids, CustomKeys)> for ConflictResolution {
    fn from((catalog, grids, custom_keys): (&Catalog, &CatalogGrids, CustomKeys)) -> Self {
        let core_keys = keybind_core_custom_keys::CustomKeys::from(custom_keys);
        let resolution = keybind_core_modification::resolution::ConflictResolution::from((
            catalog.content(),
            grids.content(),
            core_keys,
        ));
        Self {
            custom_keys: CustomKeys::from(resolution.custom_keys().clone()),
            plan: CascadePlan::from(resolution.plan().clone()),
        }
    }
}

impl ConflictResolution {
    pub fn custom_keys(&self) -> &CustomKeys {
        &self.custom_keys
    }

    pub fn plan(&self) -> &CascadePlan {
        &self.plan
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::tests::fixture::catalog_factory;

    #[test]
    fn a_resolution_contains_the_keys_with_every_move_of_its_plan() {
        let catalog = catalog_factory();
        let catalog_grids = CatalogGrids::from(&catalog);
        let text = "[AHds]\nButtonpos=0,2\n[AHhb]\nButtonpos=0,2\n";
        let custom_keys = CustomKeys::from((&catalog, text));

        let resolution = ConflictResolution::from((&catalog, &catalog_grids, custom_keys));

        let text = resolution.custom_keys().to_string();
        assert_eq!(text, "[AHds]\nButtonpos=0,2\n\n[AHhb]\nButtonpos=1,2\n\n");
        assert_eq!(resolution.plan().moves().len(), 1);
    }
}
