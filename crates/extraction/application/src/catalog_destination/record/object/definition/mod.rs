pub mod ability;
pub mod command;
pub mod item;
pub mod unit;
pub mod upgrade;

use ability::AbilityRecord;
use command::CommandRecord;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::objects::object::definition;
use item::ItemRecord;
use unit::UnitRecord;
use upgrade::UpgradeRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DefinitionRecord {
    Unit { unit: Box<UnitRecord> },
    Ability { ability: Box<AbilityRecord> },
    Upgrade { upgrade: UpgradeRecord },
    Command { command: CommandRecord },
    Item { item: ItemRecord },
}

impl Layer for DefinitionRecord {
    type Layer = ApplicationLayer;
}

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

impl From<UpgradeRecord> for DefinitionRecord {
    fn from(upgrade: UpgradeRecord) -> Self {
        Self::Upgrade { upgrade }
    }
}

impl From<ItemRecord> for DefinitionRecord {
    fn from(item: ItemRecord) -> Self {
        Self::Item { item }
    }
}

impl From<CommandRecord> for DefinitionRecord {
    fn from(command: CommandRecord) -> Self {
        Self::Command { command }
    }
}

impl From<definition::DefinitionRecord> for DefinitionRecord {
    fn from(definition: definition::DefinitionRecord) -> Self {
        match definition {
            definition::DefinitionRecord::Unit { unit } => Self::from(UnitRecord::from(*unit)),
            definition::DefinitionRecord::Ability { ability } => {
                Self::from(AbilityRecord::from(*ability))
            }
            definition::DefinitionRecord::Upgrade { upgrade } => {
                Self::from(UpgradeRecord::from(upgrade))
            }
            definition::DefinitionRecord::Item { item } => Self::from(ItemRecord::from(item)),
            definition::DefinitionRecord::Command { command } => {
                Self::from(CommandRecord::from(command))
            }
        }
    }
}
