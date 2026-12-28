use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct ObjectIdentity {
    identity: warcraft_core_identity::ObjectIdentity,
}

impl Layer for ObjectIdentity {
    type Layer = ApplicationLayer;
}

impl ObjectIdentity {
    pub const fn new(text: &'static str) -> Self {
        let identity = warcraft_core_identity::ObjectIdentity::new(text);
        Self { identity }
    }

    pub fn text(&self) -> &'static str {
        self.identity.text()
    }

    pub(crate) fn resolve_identities(
        identities: &[warcraft_core_identity::ObjectIdentity],
    ) -> impl Iterator<Item = Self> {
        identities.iter().copied().map(Self::from)
    }
}

impl From<&'static str> for ObjectIdentity {
    fn from(text: &'static str) -> Self {
        Self::new(text)
    }
}

impl From<ObjectIdentity> for warcraft_core_identity::ObjectIdentity {
    fn from(identity: ObjectIdentity) -> Self {
        identity.identity
    }
}

impl From<warcraft_core_identity::ObjectIdentity> for ObjectIdentity {
    fn from(identity: warcraft_core_identity::ObjectIdentity) -> Self {
        Self { identity }
    }
}

impl fmt::Display for ObjectIdentity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.identity, formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_identities_that_differ_in_their_case_alone_are_equal() {
        let identity = ObjectIdentity::new("Hpal");

        let counterpart = ObjectIdentity::from("hPAL");

        assert_eq!(identity, counterpart);
        assert_eq!(counterpart.text(), "hPAL");
        assert_eq!(identity.to_string(), "Hpal");
    }

    #[test]
    fn an_identity_is_translated_into_its_counterpart_of_the_core() {
        let identity = ObjectIdentity::new("Hpal");

        let counterpart = warcraft_core_identity::ObjectIdentity::from(identity);

        assert_eq!(
            counterpart,
            warcraft_core_identity::ObjectIdentity::new("Hpal")
        );
        assert_eq!(ObjectIdentity::from(counterpart), identity);
    }
}
