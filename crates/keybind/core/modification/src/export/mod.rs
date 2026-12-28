use crate::normal_form::{AbilityPositions, ShopPositions, prune_abilities};
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_catalog::Catalog;
use keybind_core_custom_keys::CustomKeys;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct KeysExport {
    custom_keys: CustomKeys,
}

impl Layer for KeysExport {
    type Layer = DomainLayer;
}

impl ValueObject for KeysExport {}

impl KeysExport {
    pub fn custom_keys(&self) -> &CustomKeys {
        &self.custom_keys
    }
}

impl From<(&Catalog, CustomKeys, &str)> for KeysExport {
    fn from((catalog, custom_keys, baseline_text): (&Catalog, CustomKeys, &str)) -> Self {
        let baseline = CustomKeys::from((catalog, baseline_text));
        let custom_keys = custom_keys.overlay_base(baseline);
        let custom_keys = AbilityPositions.complete_keys(catalog, custom_keys);
        let custom_keys = ShopPositions.complete_keys(catalog, custom_keys);
        let custom_keys = prune_abilities(catalog, custom_keys);
        Self { custom_keys }
    }
}

impl fmt::Display for KeysExport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.custom_keys)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::position::tests::fixture::custom_keys_factory;
    use alloc::string::ToString;
    use keybind_core_catalog::tests::fixture::catalog_factory;

    #[test]
    fn an_export_completes_the_file_with_the_baseline_and_its_positions() {
        let catalog = catalog_factory();
        let custom_keys = custom_keys_factory("[AHhb]\nHotkey=Z\n");
        let baseline_text = "[AHhb]\nHotkey=T\nTip=Holy Light\n[CmdStop]\nHotkey=S\n[Aall]\nHotkey=Q\n";

        let keys_export = KeysExport::from((&catalog, custom_keys, baseline_text));

        let text = keys_export.to_string();
        let sections = [
            "[AHhb]\nHotkey=Z\nButtonpos=0,2\nResearchbuttonpos=0,0\nTip=Holy Light\n\n",
            "[bspd]\nButtonpos=",
            "[CmdStop]\nHotkey=S\n\n",
            "[ngir]\nButtonpos=",
        ];
        assert_eq!(sections.map(|section| text.contains(section)), [true; 4]);
        assert!(!text.contains("[Aall]"));
        assert_eq!(keys_export.custom_keys().to_string(), text);
    }
}
