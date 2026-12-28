use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::unit_swap;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct UnitSwapRecord {
    pub former_unit: String,
    pub replacement_unit: String,
}

impl Layer for UnitSwapRecord {
    type Layer = ApplicationLayer;
}

impl From<unit_swap::UnitSwapRecord> for UnitSwapRecord {
    fn from(record: unit_swap::UnitSwapRecord) -> Self {
        let unit_swap::UnitSwapRecord {
            former_unit,
            replacement_unit,
        } = record;
        Self {
            former_unit: String::from(former_unit),
            replacement_unit: String::from(replacement_unit),
        }
    }
}
