pub mod ability;
pub mod item;
pub mod unit;

use ability::AbilityRecord;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use item::ItemRecord;
use unit::UnitRecord;
use warcraft_core_command::CommandDefinition;
use warcraft_core_upgrade::UpgradeDefinition;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DefinitionRecord {
    Unit { unit: Box<UnitRecord> },
    Ability { ability: Box<AbilityRecord> },
    Upgrade { upgrade: UpgradeDefinition },
    Command { command: CommandDefinition },
    Item { item: ItemRecord },
}

impl Layer for DefinitionRecord {
    type Layer = DomainLayer;
}

impl ValueObject for DefinitionRecord {}

impl From<UnitRecord> for DefinitionRecord {
    fn from(unit: UnitRecord) -> Self {
        let unit = Box::new(unit);
        Self::Unit { unit }
    }
}

impl From<AbilityRecord> for DefinitionRecord {
    fn from(ability: AbilityRecord) -> Self {
        let ability = Box::new(ability);
        Self::Ability { ability }
    }
}

impl From<UpgradeDefinition> for DefinitionRecord {
    fn from(upgrade: UpgradeDefinition) -> Self {
        Self::Upgrade { upgrade }
    }
}

impl From<CommandDefinition> for DefinitionRecord {
    fn from(command: CommandDefinition) -> Self {
        Self::Command { command }
    }
}

impl From<ItemRecord> for DefinitionRecord {
    fn from(item: ItemRecord) -> Self {
        Self::Item { item }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_unit_is_a_definition() {
        let unit = UnitRecord::default();

        let definition = DefinitionRecord::from(unit.clone());

        let unit = Box::new(unit);
        assert_eq!(definition, DefinitionRecord::Unit { unit });
    }

    #[test]
    fn an_ability_is_a_definition() {
        let ability = AbilityRecord::default();

        let definition = DefinitionRecord::from(ability.clone());

        let ability = Box::new(ability);
        assert_eq!(definition, DefinitionRecord::Ability { ability });
    }

    #[test]
    fn an_upgrade_is_a_definition() {
        let upgrade = UpgradeDefinition::from(3);

        let definition = DefinitionRecord::from(upgrade);

        assert_eq!(definition, DefinitionRecord::Upgrade { upgrade });
    }

    #[test]
    fn a_command_is_a_definition() {
        let command = CommandDefinition::default();

        let definition = DefinitionRecord::from(command.clone());

        assert_eq!(definition, DefinitionRecord::Command { command });
    }

    #[test]
    fn an_item_is_a_definition() {
        let item = ItemRecord::default();

        let definition = DefinitionRecord::from(item.clone());

        assert_eq!(definition, DefinitionRecord::Item { item });
    }
}
