use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::objects::object::definition::upgrade;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct UpgradeRecord {
    pub maximum_level: usize,
}

impl Layer for UpgradeRecord {
    type Layer = ApplicationLayer;
}

impl From<upgrade::UpgradeRecord> for UpgradeRecord {
    fn from(record: upgrade::UpgradeRecord) -> Self {
        let upgrade::UpgradeRecord { maximum_level } = record;
        Self { maximum_level }
    }
}
