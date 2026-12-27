use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use warcraft_core_ability::AbilityDefinition;
use warcraft_core_command::CommandDefinition;
use warcraft_core_item::ItemDefinition;
use warcraft_core_unit::UnitDefinition;
use warcraft_core_upgrade::UpgradeDefinition;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ObjectDefinition {
    Unit { unit: UnitDefinition },
    Ability { ability: AbilityDefinition },
    Upgrade { upgrade: UpgradeDefinition },
    Item { item: ItemDefinition },
    Command { command: CommandDefinition },
}

impl Layer for ObjectDefinition {
    type Layer = DomainLayer;
}

impl ValueObject for ObjectDefinition {}

impl Default for ObjectDefinition {
    fn default() -> Self {
        let unit = UnitDefinition::default();
        Self::Unit { unit }
    }
}

impl ObjectDefinition {
    pub fn maybe_unit(&self) -> Option<&UnitDefinition> {
        match self {
            Self::Unit { unit } => Some(unit),
            Self::Ability { .. }
            | Self::Upgrade { .. }
            | Self::Item { .. }
            | Self::Command { .. } => None,
        }
    }

    pub fn maybe_ability(&self) -> Option<&AbilityDefinition> {
        match self {
            Self::Ability { ability } => Some(ability),
            Self::Unit { .. } | Self::Upgrade { .. } | Self::Item { .. } | Self::Command { .. } => {
                None
            }
        }
    }

    pub fn maybe_upgrade(&self) -> Option<&UpgradeDefinition> {
        match self {
            Self::Upgrade { upgrade } => Some(upgrade),
            Self::Unit { .. } | Self::Ability { .. } | Self::Item { .. } | Self::Command { .. } => {
                None
            }
        }
    }

    pub fn maybe_item(&self) -> Option<&ItemDefinition> {
        match self {
            Self::Item { item } => Some(item),
            Self::Unit { .. }
            | Self::Ability { .. }
            | Self::Upgrade { .. }
            | Self::Command { .. } => None,
        }
    }

    pub fn maybe_command(&self) -> Option<&CommandDefinition> {
        match self {
            Self::Command { command } => Some(command),
            Self::Unit { .. } | Self::Ability { .. } | Self::Upgrade { .. } | Self::Item { .. } => {
                None
            }
        }
    }
}

impl From<UnitDefinition> for ObjectDefinition {
    fn from(unit: UnitDefinition) -> Self {
        Self::Unit { unit }
    }
}

impl From<AbilityDefinition> for ObjectDefinition {
    fn from(ability: AbilityDefinition) -> Self {
        Self::Ability { ability }
    }
}

impl From<UpgradeDefinition> for ObjectDefinition {
    fn from(upgrade: UpgradeDefinition) -> Self {
        Self::Upgrade { upgrade }
    }
}

impl From<ItemDefinition> for ObjectDefinition {
    fn from(item: ItemDefinition) -> Self {
        Self::Item { item }
    }
}

impl From<CommandDefinition> for ObjectDefinition {
    fn from(command: CommandDefinition) -> Self {
        Self::Command { command }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) mod fixture {
        use crate::definition::ObjectDefinition;
        use warcraft_core_ability::AbilityDefinition;
        use warcraft_core_command::CommandDefinition;
        use warcraft_core_item::ItemDefinition;
        use warcraft_core_unit::UnitDefinition;
        use warcraft_core_upgrade::UpgradeDefinition;

        pub(crate) fn definitions_factory() -> [ObjectDefinition; 5] {
            [
                ObjectDefinition::from(UnitDefinition::default()),
                ObjectDefinition::from(AbilityDefinition::default()),
                ObjectDefinition::from(UpgradeDefinition::default()),
                ObjectDefinition::from(ItemDefinition::default()),
                ObjectDefinition::from(CommandDefinition::default()),
            ]
        }
    }

    #[test]
    fn a_definition_yields_the_definition_of_its_own_kind_alone() {
        let definitions = fixture::definitions_factory();

        let presences = definitions.map(|definition| {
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
        assert_eq!(presences, expectation);
    }

    #[test]
    fn the_default_definition_is_the_one_of_a_unit() {
        let definition = ObjectDefinition::default();

        let unit = definition.maybe_unit();

        assert_eq!(unit, Some(&UnitDefinition::default()));
    }
}
