use alloc::vec::Vec;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Carriers {
    identities: Vec<ObjectIdentity>,
}

impl Layer for Carriers {
    type Layer = DomainLayer;
}

impl ValueObject for Carriers {}

impl Carriers {
    pub fn identities(&self) -> &[ObjectIdentity] {
        &self.identities
    }

    pub fn count(&self) -> usize {
        self.identities.len()
    }
}

impl FromIterator<ObjectIdentity> for Carriers {
    fn from_iter<Identities: IntoIterator<Item = ObjectIdentity>>(identities: Identities) -> Self {
        let mut identities = Vec::from_iter(identities);
        identities.sort_by_key(ObjectIdentity::text);
        identities.dedup();
        Self { identities }
    }
}

impl fmt::Display for Carriers {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let count = self.count();
        let texts = Vec::from_iter(self.identities.iter().map(ObjectIdentity::text));
        let text = texts.join(", ");
        write!(formatter, "[{count} carriers: {text}]")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn the_carriers_are_in_the_order_of_their_texts_without_a_repetition() {
        let identities = ["hpea", "Hpal", "hfoo", "hpea"].map(ObjectIdentity::new);

        let carriers = Carriers::from_iter(identities);

        let expectation = ["Hpal", "hfoo", "hpea"].map(ObjectIdentity::new);
        assert_eq!(carriers.identities(), expectation);
        assert_eq!(carriers.count(), 3);
        assert_eq!(carriers.to_string(), "[3 carriers: Hpal, hfoo, hpea]");
    }
}
