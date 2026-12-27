use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use warcraft_core_object::ObjectDefinition;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(super) enum SectionGroup {
    Commands,
    Abilities,
    Units,
    Products,
}

impl Layer for SectionGroup {
    type Layer = ApplicationLayer;
}

impl From<&ObjectDefinition> for SectionGroup {
    fn from(definition: &ObjectDefinition) -> Self {
        match definition {
            ObjectDefinition::Command { .. } => Self::Commands,
            ObjectDefinition::Ability { .. } => Self::Abilities,
            ObjectDefinition::Unit { .. } => Self::Units,
            ObjectDefinition::Upgrade { .. } | ObjectDefinition::Item { .. } => Self::Products,
        }
    }
}
