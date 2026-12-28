use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use keybind_core_upgrade::UpgradeDefinition;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct UpgradeRecord {
    pub maximum_level: usize,
}

impl Layer for UpgradeRecord {
    type Layer = ApplicationLayer;
}

impl From<UpgradeRecord> for UpgradeDefinition {
    fn from(upgrade_record: UpgradeRecord) -> Self {
        let UpgradeRecord { maximum_level } = upgrade_record;
        Self::from(maximum_level)
    }
}
