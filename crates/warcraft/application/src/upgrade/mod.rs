use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct UpgradeDefinition<'catalog> {
    upgrade: &'catalog warcraft_core_upgrade::UpgradeDefinition,
}

impl Layer for UpgradeDefinition<'_> {
    type Layer = ApplicationLayer;
}

impl ReadModel for UpgradeDefinition<'_> {}

impl<'catalog> From<&'catalog warcraft_core_upgrade::UpgradeDefinition>
    for UpgradeDefinition<'catalog>
{
    fn from(upgrade: &'catalog warcraft_core_upgrade::UpgradeDefinition) -> Self {
        Self { upgrade }
    }
}

impl UpgradeDefinition<'_> {
    pub fn maximum_level(&self) -> usize {
        self.upgrade.maximum_level()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::record::object::definition::upgrade::UpgradeRecord;

    #[test]
    fn an_upgrade_reads_as_its_record_states() {
        let record = UpgradeRecord { maximum_level: 3 };
        let core_definition = warcraft_core_upgrade::UpgradeDefinition::from(record);

        let definition = UpgradeDefinition::from(&core_definition);

        assert_eq!(definition.maximum_level(), 3);
    }
}
