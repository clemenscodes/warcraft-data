use core::fmt;
use domain_driven_design_application::identifier::Identifier;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct AbilityIdentity {
    object_identity: ObjectIdentity,
}

impl Layer for AbilityIdentity {
    type Layer = DomainLayer;
}

impl ValueObject for AbilityIdentity {}

impl Identifier for AbilityIdentity {}

impl AbilityIdentity {
    pub fn object_identity(&self) -> ObjectIdentity {
        self.object_identity
    }

    pub fn text(&self) -> &'static str {
        self.object_identity.text()
    }
}

impl From<ObjectIdentity> for AbilityIdentity {
    fn from(object_identity: ObjectIdentity) -> Self {
        Self { object_identity }
    }
}

impl fmt::Display for AbilityIdentity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.object_identity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn the_identity_of_an_ability_contains_the_identity_of_its_object() {
        let object_identity = ObjectIdentity::new("AHhb");

        let ability_identity = AbilityIdentity::from(object_identity);

        assert_eq!(ability_identity.object_identity(), object_identity);
        assert_eq!(ability_identity.text(), "AHhb");
        assert_eq!(ability_identity.to_string(), "AHhb");
    }
}
