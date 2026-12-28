pub(crate) mod ability;
pub(crate) mod item;
pub(crate) mod unit;

use crate::translation::coordinate::CoordinateTranslation;
use ability::AbilityTranslation;
use domain_driven_design_application::anti_corruption_layer::AntiCorruptionLayer;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use extraction_application::catalog_destination::record::object::definition;
use extraction_application::catalog_destination::record::object::definition::command;
use item::ItemTranslation;
use unit::UnitTranslation;
use warcraft_application::catalog::record::object::definition::DefinitionRecord;
use warcraft_application::catalog::record::object::definition::ability::AbilityRecord;
use warcraft_application::catalog::record::object::definition::command::CommandRecord;
use warcraft_application::catalog::record::object::definition::item::ItemRecord;
use warcraft_application::catalog::record::object::definition::unit::UnitRecord;
use warcraft_application::catalog::record::object::definition::upgrade::UpgradeRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct DefinitionTranslation<'record> {
    definition: &'record definition::DefinitionRecord,
}

impl Layer for DefinitionTranslation<'_> {
    type Layer = InfrastructureLayer;
}

impl AntiCorruptionLayer for DefinitionTranslation<'_> {}

impl<'record> From<&'record definition::DefinitionRecord> for DefinitionTranslation<'record> {
    fn from(definition: &'record definition::DefinitionRecord) -> Self {
        Self { definition }
    }
}

impl DefinitionTranslation<'_> {
    fn translate_command(command: &command::CommandRecord) -> CommandRecord {
        let command::CommandRecord {
            default_button_position,
            tip,
            ubertip,
        } = command;
        CommandRecord {
            default_button_position: CoordinateTranslation::translate_position(
                *default_button_position,
            ),
            tip: tip.clone(),
            ubertip: ubertip.clone(),
        }
    }
}

impl<'record> From<DefinitionTranslation<'record>> for DefinitionRecord<'record> {
    fn from(translation: DefinitionTranslation<'record>) -> Self {
        match translation.definition {
            definition::DefinitionRecord::Unit { unit } => {
                let unit = UnitTranslation::from(unit.as_ref());
                Self::from(UnitRecord::from(unit))
            }
            definition::DefinitionRecord::Ability { ability } => {
                let ability = AbilityTranslation::from(ability.as_ref());
                Self::from(AbilityRecord::from(ability))
            }
            definition::DefinitionRecord::Upgrade { upgrade } => {
                let maximum_level = upgrade.maximum_level;
                Self::from(UpgradeRecord { maximum_level })
            }
            definition::DefinitionRecord::Command { command } => {
                Self::from(DefinitionTranslation::translate_command(command))
            }
            definition::DefinitionRecord::Item { item } => {
                let item = ItemTranslation::from(item);
                Self::from(ItemRecord::from(item))
            }
        }
    }
}
