mod import;

use crate::catalog::Catalog;
use crate::command_card::CatalogGrids;
use crate::custom_keys::CustomKeys;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
pub use import::KeysImport;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct NormalForm {
    content: keybind_core_modification::normal_form::NormalForm,
}

impl Layer for NormalForm {
    type Layer = ApplicationLayer;
}

impl From<(&Catalog, &CatalogGrids, CustomKeys)> for NormalForm {
    fn from((catalog, grids, default_keys): (&Catalog, &CatalogGrids, CustomKeys)) -> Self {
        let core_keys = keybind_core_custom_keys::CustomKeys::from(default_keys);
        Self {
            content: keybind_core_modification::normal_form::NormalForm::from((
                catalog.content(),
                grids.content(),
                core_keys,
            )),
        }
    }
}

impl NormalForm {
    pub fn normalize_keys(&self, catalog: &Catalog, custom_keys: CustomKeys) -> CustomKeys {
        let core_keys = keybind_core_custom_keys::CustomKeys::from(custom_keys);
        CustomKeys::from(self.content.normalize_keys(catalog.content(), core_keys))
    }

    pub fn import_text(&self, catalog: &Catalog, text: &str) -> KeysImport {
        KeysImport::from(&self.content.import_text(catalog.content(), text))
    }
}
