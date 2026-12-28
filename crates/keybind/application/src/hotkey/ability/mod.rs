use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct AbilityIdentity {
    content: keybind_core_hotkey::AbilityIdentity,
}

impl Layer for AbilityIdentity {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_hotkey::AbilityIdentity> for AbilityIdentity {
    fn from(content: keybind_core_hotkey::AbilityIdentity) -> Self {
        Self { content }
    }
}

impl From<AbilityIdentity> for keybind_core_hotkey::AbilityIdentity {
    fn from(ability_identity: AbilityIdentity) -> Self {
        ability_identity.content
    }
}

impl From<ObjectIdentity> for AbilityIdentity {
    fn from(object_identity: ObjectIdentity) -> Self {
        let core_identity = keybind_core_identity::ObjectIdentity::from(object_identity);
        Self {
            content: keybind_core_hotkey::AbilityIdentity::from(core_identity),
        }
    }
}

impl AbilityIdentity {
    pub fn object_identity(&self) -> ObjectIdentity {
        ObjectIdentity::from(self.content.object_identity())
    }

    pub fn text(&self) -> &'static str {
        self.content.text()
    }
}

impl fmt::Display for AbilityIdentity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ability_has_the_identity_of_its_object() {
        let object_identity = ObjectIdentity::new("AHhb");

        let ability_identity = AbilityIdentity::from(object_identity);

        assert_eq!(ability_identity.object_identity(), object_identity);
        assert_eq!(ability_identity.text(), "AHhb");
        assert_eq!(ability_identity.to_string(), "AHhb");
    }
}
