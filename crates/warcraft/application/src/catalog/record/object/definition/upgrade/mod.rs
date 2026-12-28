use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use warcraft_core_upgrade::UpgradeDefinition;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct UpgradeRecord {
    pub maximum_level: usize,
}

impl Layer for UpgradeRecord {
    type Layer = ApplicationLayer;
}

impl From<UpgradeRecord> for UpgradeDefinition {
    fn from(record: UpgradeRecord) -> Self {
        let UpgradeRecord { maximum_level } = record;
        Self::from(maximum_level)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_record_of_an_upgrade_converts_into_its_counterpart_of_the_core() {
        let record = UpgradeRecord { maximum_level: 3 };

        let counterpart = UpgradeDefinition::from(record);

        let expectation = UpgradeDefinition::from(3);
        assert_eq!(counterpart, expectation);
    }
}
