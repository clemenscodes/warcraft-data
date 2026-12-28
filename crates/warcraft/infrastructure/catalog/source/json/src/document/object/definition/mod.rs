pub mod ability;
pub mod command;
pub mod item;
pub mod unit;
pub mod upgrade;

use ability::AbilityDocument;
use command::CommandDocument;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use item::ItemDocument;
use serde::{Deserialize, Serialize};
use unit::UnitDocument;
use upgrade::UpgradeDocument;
use warcraft_application::catalog::record::object::definition::DefinitionRecord;
use warcraft_application::catalog::record::object::definition::ability::AbilityRecord;
use warcraft_application::catalog::record::object::definition::command::CommandRecord;
use warcraft_application::catalog::record::object::definition::item::ItemRecord;
use warcraft_application::catalog::record::object::definition::unit::UnitRecord;
use warcraft_application::catalog::record::object::definition::upgrade::UpgradeRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub enum DefinitionDocument<'text> {
    Unit {
        #[serde(borrow, flatten)]
        unit: Box<UnitDocument<'text>>,
    },
    Ability {
        #[serde(borrow, flatten)]
        ability: Box<AbilityDocument<'text>>,
    },
    Upgrade {
        #[serde(flatten)]
        upgrade: UpgradeDocument,
    },
    Item {
        #[serde(borrow, flatten)]
        item: ItemDocument<'text>,
    },
    Command {
        #[serde(flatten)]
        command: CommandDocument,
    },
}

impl Layer for DefinitionDocument<'_> {
    type Layer = InfrastructureLayer;
}

impl<'text> From<UnitDocument<'text>> for DefinitionDocument<'text> {
    fn from(unit: UnitDocument<'text>) -> Self {
        let unit = Box::new(unit);
        Self::Unit { unit }
    }
}

impl<'text> From<AbilityDocument<'text>> for DefinitionDocument<'text> {
    fn from(ability: AbilityDocument<'text>) -> Self {
        let ability = Box::new(ability);
        Self::Ability { ability }
    }
}

impl From<UpgradeDocument> for DefinitionDocument<'_> {
    fn from(upgrade: UpgradeDocument) -> Self {
        Self::Upgrade { upgrade }
    }
}

impl<'text> From<ItemDocument<'text>> for DefinitionDocument<'text> {
    fn from(item: ItemDocument<'text>) -> Self {
        Self::Item { item }
    }
}

impl From<CommandDocument> for DefinitionDocument<'_> {
    fn from(command: CommandDocument) -> Self {
        Self::Command { command }
    }
}

impl<'text> From<DefinitionRecord<'text>> for DefinitionDocument<'text> {
    fn from(record: DefinitionRecord<'text>) -> Self {
        match record {
            DefinitionRecord::Unit { unit } => {
                let unit = UnitDocument::from(*unit);
                Self::from(unit)
            }
            DefinitionRecord::Ability { ability } => {
                let ability = AbilityDocument::from(*ability);
                Self::from(ability)
            }
            DefinitionRecord::Upgrade { upgrade } => {
                let upgrade = UpgradeDocument::from(upgrade);
                Self::from(upgrade)
            }
            DefinitionRecord::Item { item } => {
                let item = ItemDocument::from(item);
                Self::from(item)
            }
            DefinitionRecord::Command { command } => {
                let command = CommandDocument::from(command);
                Self::from(command)
            }
        }
    }
}

impl<'text> From<DefinitionDocument<'text>> for DefinitionRecord<'text> {
    fn from(document: DefinitionDocument<'text>) -> Self {
        match document {
            DefinitionDocument::Unit { unit } => {
                let unit = UnitRecord::from(*unit);
                Self::from(unit)
            }
            DefinitionDocument::Ability { ability } => {
                let ability = AbilityRecord::from(*ability);
                Self::from(ability)
            }
            DefinitionDocument::Upgrade { upgrade } => {
                let upgrade = UpgradeRecord::from(upgrade);
                Self::from(upgrade)
            }
            DefinitionDocument::Item { item } => {
                let item = ItemRecord::from(item);
                Self::from(item)
            }
            DefinitionDocument::Command { command } => {
                let command = CommandRecord::from(command);
                Self::from(command)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEFINITION_TEXT: &str = r#"[{"unit":{}},{"ability":{}},{"upgrade":{}},{"item":{}},{"command":{}}]"#;

    mod fixture {
        use super::*;

        pub(super) fn records_factory() -> [DefinitionRecord<'static>; 5] {
            [
                DefinitionRecord::from(UnitRecord::default()),
                DefinitionRecord::from(AbilityRecord::default()),
                DefinitionRecord::from(UpgradeRecord::default()),
                DefinitionRecord::from(ItemRecord::default()),
                DefinitionRecord::from(CommandRecord::default()),
            ]
        }
    }

    #[test]
    fn every_kind_of_definition_is_named_by_its_kind() {
        let records = fixture::records_factory();

        let documents = records.map(DefinitionDocument::from);

        let text = serde_json::to_string(&documents).unwrap();
        assert_eq!(text, DEFINITION_TEXT);
    }

    #[test]
    fn every_kind_of_definition_reads_from_its_text() {
        let records = fixture::records_factory();

        let documents: [DefinitionDocument<'static>; 5] = serde_json::from_str(DEFINITION_TEXT)
            .unwrap();

        assert_eq!(documents.map(DefinitionRecord::from), records);
    }

    #[test]
    fn an_unknown_field_of_a_definition_is_an_error() {
        let text = r#"{"upgrade":{"range":3}}"#;

        let outcome: Result<DefinitionDocument<'static>, _> = serde_json::from_str(text);

        let error = outcome.unwrap_err();
        assert!(error.to_string().contains("unknown field `range`"));
    }
}
