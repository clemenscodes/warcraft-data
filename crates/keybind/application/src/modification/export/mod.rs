use crate::catalog::Catalog;
use crate::custom_keys::CustomKeys;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct KeysExport {
    content: keybind_core_modification::export::KeysExport,
}

impl Layer for KeysExport {
    type Layer = ApplicationLayer;
}

impl From<(&Catalog, CustomKeys, &str)> for KeysExport {
    fn from((catalog, custom_keys, base_text): (&Catalog, CustomKeys, &str)) -> Self {
        let core_keys = keybind_core_custom_keys::CustomKeys::from(custom_keys);
        Self {
            content: keybind_core_modification::export::KeysExport::from((
                catalog.content(),
                core_keys,
                base_text,
            )),
        }
    }
}

impl fmt::Display for KeysExport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::tests::fixture::catalog_factory;

    #[test]
    fn an_export_completes_the_keys_with_the_base_text() {
        let catalog = catalog_factory();
        let custom_keys = CustomKeys::from((&catalog, "[AHhb]\nHotkey=Z\n"));
        let base_text = "[AHhb]\nHotkey=T\nTip=Holy Light\n";

        let keys_export = KeysExport::from((&catalog, custom_keys, base_text));

        let section = "[AHhb]\nHotkey=Z\nButtonpos=0,2\nResearchbuttonpos=0,0\nTip=Holy Light\n\n";
        assert!(keys_export.to_string().contains(section));
    }
}
