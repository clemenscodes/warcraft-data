use core::fmt;
use domain_driven_design_application::identifier::Identifier;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_hotkey::AbilityIdentity;
use keybind_core_identity::ObjectIdentity;

const ROOT_IDENTITIES: [ObjectIdentity; 2] = [
    ObjectIdentity::new("Aro1"),
    ObjectIdentity::new("Aro2"),
];

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum SlotIdentity {
    Ability { ability_identity: AbilityIdentity },
    OffState { ability_identity: AbilityIdentity },
    Command { command_identity: ObjectIdentity },
}

impl Layer for SlotIdentity {
    type Layer = DomainLayer;
}

impl ValueObject for SlotIdentity {}

impl Identifier for SlotIdentity {}

impl SlotIdentity {
    pub fn object_identity(&self) -> ObjectIdentity {
        match self {
            Self::Ability { ability_identity } | Self::OffState { ability_identity } => {
                ability_identity.object_identity()
            }
            Self::Command { command_identity } => *command_identity,
        }
    }

    pub fn text(&self) -> &'static str {
        self.object_identity().text()
    }

    pub fn has_pinned_position(&self) -> bool {
        match self {
            Self::Ability { .. } | Self::OffState { .. } => {
                ROOT_IDENTITIES.contains(&self.object_identity())
            }
            Self::Command { .. } => true,
        }
    }
}

impl fmt::Display for SlotIdentity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.text())
    }
}

#[cfg(any(test, feature = "fixture"))]
pub(crate) mod tests {
    #[cfg(test)]
    use super::*;
    #[cfg(test)]
    use alloc::string::ToString;
    #[cfg(test)]
    use alloc::vec::Vec;

    pub mod fixture {
        use crate::slot_identity::SlotIdentity;
        use keybind_core_hotkey::AbilityIdentity;
        use keybind_core_identity::ObjectIdentity;

        pub fn ability_factory(text: &'static str) -> SlotIdentity {
            let ability_identity = AbilityIdentity::from(ObjectIdentity::new(text));
            SlotIdentity::Ability { ability_identity }
        }

        pub fn off_state_factory(text: &'static str) -> SlotIdentity {
            let ability_identity = AbilityIdentity::from(ObjectIdentity::new(text));
            SlotIdentity::OffState { ability_identity }
        }

        pub fn command_factory(text: &'static str) -> SlotIdentity {
            let command_identity = ObjectIdentity::new(text);
            SlotIdentity::Command { command_identity }
        }
    }

    #[test]
    fn a_slot_reads_as_the_identity_of_its_object() {
        let slot_identities = [
            fixture::ability_factory("Ahrl"),
            fixture::off_state_factory("Ahrl"),
            fixture::command_factory("CmdAttack"),
        ];

        let texts = slot_identities.map(|slot_identity| slot_identity.to_string());

        assert_eq!(texts, ["Ahrl", "Ahrl", "CmdAttack"]);
    }

    #[test]
    fn a_slot_contains_the_identity_of_its_object() {
        let slot_identities = [
            fixture::ability_factory("Ahrl"),
            fixture::command_factory("CmdMove"),
        ];

        let object_identities = slot_identities
            .map(|slot_identity| slot_identity.object_identity());

        let expectation = ["Ahrl", "CmdMove"].map(ObjectIdentity::from);
        assert_eq!(object_identities, expectation);
    }

    #[test]
    fn an_ability_and_its_off_state_are_two_slots_of_the_same_object() {
        let ability = fixture::ability_factory("AHbh");

        let off_state = fixture::off_state_factory("AHbh");

        assert_eq!(ability.object_identity(), off_state.object_identity());
        assert_ne!(ability, off_state);
    }

    #[test]
    fn every_command_and_the_roots_of_an_ancient_have_a_pinned_position() {
        let slot_identities = [
            fixture::command_factory("CmdAttack"),
            fixture::ability_factory("Aro1"),
            fixture::off_state_factory("Aro2"),
            fixture::ability_factory("Ahrl"),
            fixture::off_state_factory("Ahrl"),
        ];

        let slot_identities = slot_identities
            .into_iter()
            .filter(SlotIdentity::has_pinned_position);

        let texts = Vec::from_iter(slot_identities.map(|slot_identity| slot_identity.text()));
        assert_eq!(texts, ["CmdAttack", "Aro1", "Aro2"]);
    }
}
