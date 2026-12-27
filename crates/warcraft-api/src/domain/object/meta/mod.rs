//! [`WarcraftObjectMeta`]: the kind-specific metadata carried by a
//! `WarcraftObject`.

use crate::domain::ability::AbilityMeta;
use crate::domain::command::CommandMeta;
use crate::domain::item::ItemMeta;
use crate::domain::unit::UnitMeta;
use crate::domain::upgrade::UpgradeMeta;
use stack_domain_driven_design_core::layer::DomainLayer;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::value_object::ValueObject;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WarcraftObjectMeta {
    Unit(UnitMeta),
    Ability(AbilityMeta),
    Upgrade(UpgradeMeta),
    Item(ItemMeta),
    Command(CommandMeta),
}

impl Default for WarcraftObjectMeta {
    fn default() -> Self {
        Self::Unit(UnitMeta::default())
    }
}

// DDD role: immutable, equality-by-value → Value Object (now that every variant
// is `Eq` via the fixed-point quantity VOs).
impl Layer for WarcraftObjectMeta {
    type Layer = DomainLayer;
}
impl ValueObject for WarcraftObjectMeta {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warcraft_object_meta_default_is_unit_variant() {
        matches!(WarcraftObjectMeta::default(), WarcraftObjectMeta::Unit(_));
    }
}
