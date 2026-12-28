mod identity;
mod slot;

use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use identity::CardIdentity;
pub use slot::CarrierSlot;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CarrierCard {
    card_identity: CardIdentity,
    node_indexes: Vec<usize>,
}

impl Layer for CarrierCard {
    type Layer = DomainLayer;
}

impl ValueObject for CarrierCard {}

impl CarrierCard {
    pub fn card_identity(&self) -> CardIdentity {
        self.card_identity
    }

    pub fn node_indexes(&self) -> &[usize] {
        &self.node_indexes
    }
}

impl From<(CardIdentity, Vec<usize>)> for CarrierCard {
    fn from((card_identity, node_indexes): (CardIdentity, Vec<usize>)) -> Self {
        Self {
            card_identity,
            node_indexes,
        }
    }
}
