use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct ObjectIdentity {
    content: keybind_core_identity::ObjectIdentity,
}

impl Layer for ObjectIdentity {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_identity::ObjectIdentity> for ObjectIdentity {
    fn from(content: keybind_core_identity::ObjectIdentity) -> Self {
        Self { content }
    }
}

impl From<ObjectIdentity> for keybind_core_identity::ObjectIdentity {
    fn from(object_identity: ObjectIdentity) -> Self {
        object_identity.content
    }
}

impl From<&'static str> for ObjectIdentity {
    fn from(text: &'static str) -> Self {
        Self::new(text)
    }
}

impl ObjectIdentity {
    pub const fn new(text: &'static str) -> Self {
        let content = keybind_core_identity::ObjectIdentity::new(text);
        Self { content }
    }

    pub fn text(&self) -> &'static str {
        self.content.text()
    }
}

impl fmt::Display for ObjectIdentity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_identities_are_equal_in_every_case_of_their_letters() {
        let texts = ["AHhb", "ahHB"];

        let identities = texts.map(ObjectIdentity::from);

        assert_eq!(identities[0], identities[1]);
        assert_eq!(identities[1].text(), "ahHB");
        assert_eq!(identities[0].to_string(), "AHhb");
    }

    #[test]
    fn an_identity_survives_the_core() {
        let identity = ObjectIdentity::new("hfoo");

        let core_identity = keybind_core_identity::ObjectIdentity::from(identity);

        assert_eq!(core_identity.text(), "hfoo");
        assert_eq!(ObjectIdentity::from(core_identity), identity);
    }
}
