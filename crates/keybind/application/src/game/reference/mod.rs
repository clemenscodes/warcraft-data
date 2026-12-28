use crate::catalog::Catalog;
use crate::command_card::{CatalogGrids, UnitGrids};
use crate::custom_keys::CustomKeys;
use crate::identity::ObjectIdentity;
use crate::modification::normal_form::{KeysImport, NormalForm};
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct GameReference {
    catalog: Catalog,
    catalog_grids: CatalogGrids,
    normal_form: Arc<NormalForm>,
}

impl Layer for GameReference {
    type Layer = ApplicationLayer;
}

impl ApplicationService for GameReference {}

impl From<(Catalog, &str)> for GameReference {
    fn from((catalog, default_text): (Catalog, &str)) -> Self {
        let catalog_grids = CatalogGrids::from(&catalog);
        let default_keys = CustomKeys::from((&catalog, default_text));
        let normal_form = NormalForm::from((&catalog, &catalog_grids, default_keys));
        Self {
            catalog,
            catalog_grids,
            normal_form: Arc::new(normal_form),
        }
    }
}

impl GameReference {
    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }

    pub fn catalog_grids(&self) -> &CatalogGrids {
        &self.catalog_grids
    }

    pub fn resolve_unit_grids(&self, unit: ObjectIdentity) -> UnitGrids {
        let unit_grids = self.catalog_grids.maybe_unit(unit);
        unit_grids.cloned().unwrap_or_else(|| UnitGrids::from(unit))
    }

    pub fn parse_keys(&self, text: &str) -> CustomKeys {
        let custom_keys = CustomKeys::from((&self.catalog, text));
        self.normalize_keys(custom_keys)
    }

    pub fn normalize_keys(&self, custom_keys: CustomKeys) -> CustomKeys {
        self.normal_form.normalize_keys(&self.catalog, custom_keys)
    }

    pub fn import_text(&self, text: &str) -> KeysImport {
        self.normal_form.import_text(&self.catalog, text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::tests::fixture::catalog_factory;

    #[test]
    fn a_text_reads_as_its_normal_form_over_the_default_keys() {
        let game_reference = GameReference::from((catalog_factory(), "[AHhb]\nHotkey=T\n"));

        let custom_keys = game_reference.parse_keys("[AHds]\nHotkey=D\n");

        let keys_import = game_reference.import_text("[AHds]\nHotkey=D\n");
        let normal_keys = game_reference.normalize_keys(custom_keys.clone());
        assert!(custom_keys.to_string().contains("[AHhb]\nHotkey=T\n"));
        assert!(custom_keys.to_string().contains("[AHds]\nHotkey=D\n"));
        assert_eq!(keys_import.custom_keys(), &custom_keys);
        assert_eq!(keys_import.ability_count(), 1);
        assert_eq!(keys_import.command_count(), 0);
        assert_eq!(normal_keys, custom_keys);
    }

    #[test]
    fn a_unit_has_its_grids_and_an_unknown_unit_the_empty_ones() {
        let game_reference = GameReference::from((catalog_factory(), ""));
        let units = ["Hpal", "none"].map(ObjectIdentity::new);

        let unit_grids = units.map(|unit| game_reference.resolve_unit_grids(unit));

        let catalog_grids = CatalogGrids::from(game_reference.catalog());
        assert_eq!(game_reference.catalog_grids(), &catalog_grids);
        assert_eq!(catalog_grids.maybe_unit(units[0]), Some(&unit_grids[0]));
        assert_eq!(unit_grids[1], UnitGrids::from(units[1]));
    }
}
