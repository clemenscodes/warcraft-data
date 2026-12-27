pub mod ability;
pub mod command;
pub mod item;
pub mod unit;
pub mod upgrade;

use ability::AbilityRecord;
use command::CommandRecord;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use item::ItemRecord;
use serde::{Deserialize, Serialize};
use unit::UnitRecord;
use upgrade::UpgradeRecord;
use warcraft_core_ability::AbilityDefinition;
use warcraft_core_command::CommandDefinition;
use warcraft_core_item::ItemDefinition;
use warcraft_core_object::ObjectDefinition;
use warcraft_core_unit::UnitDefinition;
use warcraft_core_upgrade::UpgradeDefinition;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub enum DefinitionRecord<'text> {
    Unit {
        #[serde(borrow, flatten)]
        unit: Box<UnitRecord<'text>>,
    },
    Ability {
        #[serde(borrow, flatten)]
        ability: Box<AbilityRecord<'text>>,
    },
    Upgrade {
        #[serde(flatten)]
        upgrade: UpgradeRecord,
    },
    Item {
        #[serde(borrow, flatten)]
        item: ItemRecord<'text>,
    },
    Command {
        #[serde(flatten)]
        command: CommandRecord,
    },
}

impl Layer for DefinitionRecord<'_> {
    type Layer = InfrastructureLayer;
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
    fn every_kind_of_definition_is_named_by_its_kind() {
        let definitions = [
            DefinitionRecord::from(UnitRecord::default()),
            DefinitionRecord::from(AbilityRecord::default()),
            DefinitionRecord::from(UpgradeRecord::default()),
            DefinitionRecord::from(ItemRecord::default()),
            DefinitionRecord::from(CommandRecord::default()),
        ];

        let text = serde_json::to_string(&definitions).unwrap();

        let expectation = r#"[{"unit":{}},{"ability":{}},{"upgrade":{}},{"item":{}},{"command":{}}]"#;
        assert_eq!(text, expectation);
    }

    #[test]
    fn every_kind_of_definition_reads_from_its_text() {
        let text = r#"[{"unit":{}},{"ability":{}},{"upgrade":{}},{"item":{}},{"command":{}}]"#;

        let records: [DefinitionRecord<'static>; 5] = serde_json::from_str(text).unwrap();

        let expectation = [
            ObjectDefinition::from(UnitDefinition::default()),
            ObjectDefinition::from(AbilityDefinition::default()),
            ObjectDefinition::from(UpgradeDefinition::default()),
            ObjectDefinition::from(ItemDefinition::default()),
            ObjectDefinition::from(CommandDefinition::default()),
        ];
        assert_eq!(records.map(ObjectDefinition::from), expectation);
    }

    #[test]
    fn an_unknown_field_of_a_definition_is_an_error() {
        let text = r#"{"upgrade":{"range":3}}"#;

        let outcome: Result<DefinitionRecord<'static>, _> = serde_json::from_str(text);

        let error = outcome.unwrap_err();
        assert!(error.to_string().contains("unknown field `range`"));
    }
}
