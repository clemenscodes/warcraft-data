use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct TierSelection {
    tier_indexes: BTreeMap<ObjectIdentity, usize>,
}

impl Layer for TierSelection {
    type Layer = ApplicationLayer;
}

impl TierSelection {
    pub fn tier_index(&self, object_identity: ObjectIdentity) -> usize {
        let tier_index = self.tier_indexes.get(&object_identity);
        tier_index.copied().unwrap_or_default()
    }

    pub fn set_tier_index(self, object_identity: ObjectIdentity, tier_index: usize) -> Self {
        let Self { mut tier_indexes } = self;
        tier_indexes.insert(object_identity, tier_index);
        Self { tier_indexes }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_object_without_a_selected_tier_has_the_first_one() {
        let object_identity = ObjectIdentity::new("AHhb");

        let tier_selection = TierSelection::default().set_tier_index(object_identity, 2);

        assert_eq!(tier_selection.tier_index(object_identity), 2);
        assert_eq!(tier_selection.tier_index(ObjectIdentity::new("AHds")), 0);
    }
}
