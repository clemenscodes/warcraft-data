pub mod ability;
pub mod command;
pub mod item;
pub mod unit;
pub mod upgrade;

use ability::AbilityRecord;
use command::CommandRecord;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use item::ItemRecord;
use unit::UnitRecord;
use upgrade::UpgradeRecord;
use warcraft_core_ability::AbilityDefinition;
use warcraft_core_object::{CommandDefinition, ItemDefinition, ObjectDefinition};
use warcraft_core_unit::UnitDefinition;
use warcraft_core_upgrade::UpgradeDefinition;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DefinitionRecord<'text> {
    Unit { unit: Box<UnitRecord<'text>> },
    Ability { ability: Box<AbilityRecord<'text>> },
    Upgrade { upgrade: UpgradeRecord },
    Item { item: ItemRecord<'text> },
    Command { command: CommandRecord },
}

impl Default for DefinitionRecord<'_> {
    fn default() -> Self {
        let unit = UnitRecord::default();
        Self::from(unit)
    }
}

impl Layer for DefinitionRecord<'_> {
    type Layer = ApplicationLayer;
}

impl<'text> From<UnitRecord<'text>> for DefinitionRecord<'text> {
    fn from(unit: UnitRecord<'text>) -> Self {
        let unit = Box::new(unit);
        Self::Unit { unit }
    }
}

impl<'text> From<AbilityRecord<'text>> for DefinitionRecord<'text> {
    fn from(ability: AbilityRecord<'text>) -> Self {
        let ability = Box::new(ability);
        Self::Ability { ability }
    }
}

impl From<UpgradeRecord> for DefinitionRecord<'_> {
    fn from(upgrade: UpgradeRecord) -> Self {
        Self::Upgrade { upgrade }
    }
}

impl<'text> From<ItemRecord<'text>> for DefinitionRecord<'text> {
    fn from(item: ItemRecord<'text>) -> Self {
        Self::Item { item }
    }
}

impl From<CommandRecord> for DefinitionRecord<'_> {
    fn from(command: CommandRecord) -> Self {
        Self::Command { command }
    }
}

impl From<DefinitionRecord<'static>> for ObjectDefinition {
    fn from(record: DefinitionRecord<'static>) -> Self {
        match record {
            DefinitionRecord::Unit { unit } => {
                let definition = UnitDefinition::from(*unit);
                Self::from(definition)
            }
            DefinitionRecord::Ability { ability } => {
                let definition = AbilityDefinition::from(*ability);
                Self::from(definition)
            }
            DefinitionRecord::Upgrade { upgrade } => {
                let definition = UpgradeDefinition::from(upgrade);
                Self::from(definition)
            }
            DefinitionRecord::Item { item } => {
                let definition = ItemDefinition::from(item);
                Self::from(definition)
            }
            DefinitionRecord::Command { command } => {
                let definition = CommandDefinition::from(command);
                Self::from(definition)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_definition_converts_into_its_counterpart_of_the_core() {
        let records = [
            DefinitionRecord::default(),
            DefinitionRecord::from(AbilityRecord::default()),
            DefinitionRecord::from(UpgradeRecord::default()),
            DefinitionRecord::from(ItemRecord::default()),
            DefinitionRecord::from(CommandRecord::default()),
        ];

        let definitions = records.map(ObjectDefinition::from);

        let expectation = [
            ObjectDefinition::from(UnitDefinition::default()),
            ObjectDefinition::from(AbilityDefinition::default()),
            ObjectDefinition::from(UpgradeDefinition::default()),
            ObjectDefinition::from(ItemDefinition::default()),
            ObjectDefinition::from(CommandDefinition::default()),
        ];
        assert_eq!(definitions, expectation);
    }
}
