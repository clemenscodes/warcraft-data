use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_upgrade::UnitSwap;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct UnitSwapRecord<'text> {
    pub former_unit: &'text str,
    pub replacement_unit: &'text str,
}

impl Layer for UnitSwapRecord<'_> {
    type Layer = InfrastructureLayer;
}

impl From<UnitSwapRecord<'static>> for UnitSwap {
    fn from(record: UnitSwapRecord<'static>) -> Self {
        let UnitSwapRecord {
            former_unit,
            replacement_unit,
        } = record;
        let former_unit = ObjectIdentity::from(former_unit);
        let replacement_unit = ObjectIdentity::from(replacement_unit);
        Self::from((former_unit, replacement_unit))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_unit_swap_reads_from_its_text() {
        let text = r#"{"former_unit":"hmtt","replacement_unit":"hrtt"}"#;

        let record: UnitSwapRecord<'static> = serde_json::from_str(text).unwrap();

        let unit_swap = UnitSwap::from(record.clone());
        assert_eq!(unit_swap.former_unit().text(), "hmtt");
        assert_eq!(unit_swap.replacement_unit().text(), "hrtt");
        assert_eq!(serde_json::to_string(&record).unwrap(), text);
    }
}
