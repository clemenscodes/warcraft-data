pub mod ability;
pub mod command;
pub mod unit;
pub mod upgrade;

use ability::AbilityRecord;
use command::CommandRecord;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use keybind_core_ability::AbilityDefinition;
use keybind_core_object::{CommandDefinition, ObjectDefinition};
use keybind_core_unit::UnitDefinition;
use keybind_core_upgrade::UpgradeDefinition;
use unit::UnitRecord;
use upgrade::UpgradeRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DefinitionRecord {
    Unit { unit: UnitRecord },
    Ability { ability: Box<AbilityRecord> },
    Upgrade { upgrade: UpgradeRecord },
    Item,
    Command { command: CommandRecord },
}

impl Layer for DefinitionRecord {
    type Layer = ApplicationLayer;
}

impl Default for DefinitionRecord {
    fn default() -> Self {
        let unit = UnitRecord::default();
        Self::Unit { unit }
    }
}

impl From<DefinitionRecord> for ObjectDefinition {
    fn from(definition_record: DefinitionRecord) -> Self {
        match definition_record {
            DefinitionRecord::Unit { unit } => Self::from(UnitDefinition::from(unit)),
            DefinitionRecord::Ability { ability } => Self::from(AbilityDefinition::from(*ability)),
            DefinitionRecord::Upgrade { upgrade } => Self::from(UpgradeDefinition::from(upgrade)),
            DefinitionRecord::Item => Self::Item,
            DefinitionRecord::Command { command } => Self::from(CommandDefinition::from(command)),
        }
    }
}
