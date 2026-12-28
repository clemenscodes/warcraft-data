use crate::definition::ObjectDefinition;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum ObjectKind {
    #[default]
    Unit,
    Ability,
    Upgrade,
    Item,
    Command,
}

impl Layer for ObjectKind {
    type Layer = DomainLayer;
}

impl ValueObject for ObjectKind {}

impl From<&ObjectDefinition> for ObjectKind {
    fn from(definition: &ObjectDefinition) -> Self {
        match definition {
            ObjectDefinition::Unit { .. } => Self::Unit,
            ObjectDefinition::Ability { .. } => Self::Ability,
            ObjectDefinition::Upgrade { .. } => Self::Upgrade,
            ObjectDefinition::Item { .. } => Self::Item,
            ObjectDefinition::Command { .. } => Self::Command,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::definition::tests::fixture::definitions_factory;

    #[test]
    fn the_definition_decides_the_kind_of_an_object() {
        let definitions = definitions_factory();

        let kinds = definitions.each_ref().map(ObjectKind::from);

        let expectation = [
            ObjectKind::Unit,
            ObjectKind::Ability,
            ObjectKind::Upgrade,
            ObjectKind::Item,
            ObjectKind::Command,
        ];
        assert_eq!(kinds, expectation);
    }
}
