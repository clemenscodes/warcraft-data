use crate::ability::AbilityDefinition;
use crate::command::CommandDefinition;
use crate::item::ItemDefinition;
use crate::unit::UnitDefinition;
use crate::upgrade::UpgradeDefinition;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum ObjectDefinition<'catalog> {
    Unit {
        unit: UnitDefinition<'catalog>,
    },
    Ability {
        ability: AbilityDefinition<'catalog>,
    },
    Upgrade {
        upgrade: UpgradeDefinition<'catalog>,
    },
    Item {
        item: ItemDefinition<'catalog>,
    },
    Command {
        command: CommandDefinition<'catalog>,
    },
}

impl Layer for ObjectDefinition<'_> {
    type Layer = ApplicationLayer;
}

impl ReadModel for ObjectDefinition<'_> {}

impl<'catalog> From<&'catalog warcraft_core_object::ObjectDefinition>
    for ObjectDefinition<'catalog>
{
    fn from(definition: &'catalog warcraft_core_object::ObjectDefinition) -> Self {
        match definition {
            warcraft_core_object::ObjectDefinition::Unit { unit } => {
                let unit = UnitDefinition::from(unit);
                Self::Unit { unit }
            }
            warcraft_core_object::ObjectDefinition::Ability { ability } => {
                let ability = AbilityDefinition::from(ability);
                Self::Ability { ability }
            }
            warcraft_core_object::ObjectDefinition::Upgrade { upgrade } => {
                let upgrade = UpgradeDefinition::from(upgrade);
                Self::Upgrade { upgrade }
            }
            warcraft_core_object::ObjectDefinition::Item { item } => {
                let item = ItemDefinition::from(item);
                Self::Item { item }
            }
            warcraft_core_object::ObjectDefinition::Command { command } => {
                let command = CommandDefinition::from(command);
                Self::Command { command }
            }
        }
    }
}

impl<'catalog> ObjectDefinition<'catalog> {
    pub fn maybe_unit(&self) -> Option<UnitDefinition<'catalog>> {
        match self {
            Self::Unit { unit } => Some(*unit),
            Self::Ability { .. }
            | Self::Upgrade { .. }
            | Self::Item { .. }
            | Self::Command { .. } => None,
        }
    }

    pub fn maybe_ability(&self) -> Option<AbilityDefinition<'catalog>> {
        match self {
            Self::Ability { ability } => Some(*ability),
            Self::Unit { .. } | Self::Upgrade { .. } | Self::Item { .. } | Self::Command { .. } => {
                None
            }
        }
    }

    pub fn maybe_upgrade(&self) -> Option<UpgradeDefinition<'catalog>> {
        match self {
            Self::Upgrade { upgrade } => Some(*upgrade),
            Self::Unit { .. } | Self::Ability { .. } | Self::Item { .. } | Self::Command { .. } => {
                None
            }
        }
    }

    pub fn maybe_item(&self) -> Option<ItemDefinition<'catalog>> {
        match self {
            Self::Item { item } => Some(*item),
            Self::Unit { .. }
            | Self::Ability { .. }
            | Self::Upgrade { .. }
            | Self::Command { .. } => None,
        }
    }

    pub fn maybe_command(&self) -> Option<CommandDefinition<'catalog>> {
        match self {
            Self::Command { command } => Some(*command),
            Self::Unit { .. } | Self::Ability { .. } | Self::Upgrade { .. } | Self::Item { .. } => {
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ObjectDefinition;
    use warcraft_core_ability::AbilityDefinition;
    use warcraft_core_object::{CommandDefinition, ItemDefinition};
    use warcraft_core_unit::UnitDefinition;
    use warcraft_core_upgrade::UpgradeDefinition;

    #[test]
    fn a_definition_answers_for_its_own_kind_alone() {
        let core_definitions = [
            warcraft_core_object::ObjectDefinition::from(UnitDefinition::default()),
            warcraft_core_object::ObjectDefinition::from(AbilityDefinition::default()),
            warcraft_core_object::ObjectDefinition::from(UpgradeDefinition::default()),
            warcraft_core_object::ObjectDefinition::from(ItemDefinition::default()),
            warcraft_core_object::ObjectDefinition::from(CommandDefinition::default()),
        ];

        let definitions = core_definitions.each_ref().map(ObjectDefinition::from);

        let kinds = definitions.map(|definition| {
            [
                definition.maybe_unit().is_some(),
                definition.maybe_ability().is_some(),
                definition.maybe_upgrade().is_some(),
                definition.maybe_item().is_some(),
                definition.maybe_command().is_some(),
            ]
        });
        let expectation = [
            [true, false, false, false, false],
            [false, true, false, false, false],
            [false, false, true, false, false],
            [false, false, false, true, false],
            [false, false, false, false, true],
        ];
        assert_eq!(kinds, expectation);
    }
}
