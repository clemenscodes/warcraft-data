mod card;
mod conflict;
mod policy;
mod tier;

pub use card::CardHotkeys;
pub use conflict::HotkeyConflict;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_catalog::Catalog;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_hotkey::{AbilityIdentity, ButtonRole, Hotkey, HotkeyTarget, HotkeyToken};
pub use policy::HotkeyPolicy;
pub use tier::UpgradeTiers;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct HotkeyAssignment {
    target: HotkeyTarget,
    token: Option<HotkeyToken>,
}

impl Layer for HotkeyAssignment {
    type Layer = DomainLayer;
}

impl ValueObject for HotkeyAssignment {}

impl HotkeyAssignment {
    pub fn change_keys(&self, catalog: &Catalog, custom_keys: CustomKeys) -> CustomKeys {
        match self.target {
            HotkeyTarget::AbilityButton {
                ability_identity,
                button_role,
            } => {
                let object_identity = ability_identity.object_identity();
                let counterparts = catalog.ability_counterparts(object_identity);
                let abilities = [object_identity]
                    .into_iter()
                    .chain(counterparts.iter().copied());
                abilities.map(AbilityIdentity::from).fold(
                    custom_keys,
                    |custom_keys, ability_identity| {
                        self.change_button(catalog, custom_keys, ability_identity, button_role)
                    },
                )
            }
            HotkeyTarget::Command { command_identity } => {
                custom_keys.change_command(command_identity, |command_binding| {
                    let hotkey = self.compose_hotkey(command_binding.maybe_hotkey(), 0);
                    command_binding.set_hotkey(hotkey)
                })
            }
        }
    }

    fn change_button(
        &self,
        catalog: &Catalog,
        custom_keys: CustomKeys,
        ability_identity: AbilityIdentity,
        button_role: ButtonRole,
    ) -> CustomKeys {
        let tier_count = match button_role {
            ButtonRole::OnButton | ButtonRole::ResearchButton => {
                UpgradeTiers::from((catalog, ability_identity)).count()
            }
            ButtonRole::OffButton => 0,
        };
        custom_keys.change_ability(ability_identity, |ability_binding| {
            ability_binding.change_button(button_role, |button| {
                let hotkey = self.compose_hotkey(button.maybe_hotkey(), tier_count);
                button.set_hotkey(hotkey)
            })
        })
    }

    fn compose_hotkey(&self, present_hotkey: Option<Hotkey>, tier_count: usize) -> Option<Hotkey> {
        let level_count = present_hotkey.map_or(0, |hotkey| hotkey.count_levels());
        let token = self.token?;
        Some(Hotkey::from((token, level_count.max(tier_count))))
    }
}

impl From<(HotkeyTarget, Option<HotkeyToken>)> for HotkeyAssignment {
    fn from((target, token): (HotkeyTarget, Option<HotkeyToken>)) -> Self {
        Self { target, token }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::position::tests::fixture::custom_keys_factory;
    use alloc::string::ToString;
    use fixture::token_factory;
    use keybind_core_catalog::tests::fixture::catalog_factory;
    use keybind_core_identity::ObjectIdentity;

    mod fixture {
        use keybind_core_hotkey::{AbilityIdentity, ButtonRole, HotkeyTarget, HotkeyToken};
        use keybind_core_identity::ObjectIdentity;

        pub(super) fn token_factory(text: &str) -> HotkeyToken {
            text.parse().unwrap()
        }

        pub(super) fn target_factory(text: &'static str, button_role: ButtonRole) -> HotkeyTarget {
            let ability_identity = AbilityIdentity::from(ObjectIdentity::new(text));
            HotkeyTarget::from((ability_identity, button_role))
        }
    }

    #[test]
    fn an_upgrade_takes_a_token_for_every_tier() {
        let target = fixture::target_factory("Rhme", ButtonRole::OnButton);
        let hotkey_assignment = HotkeyAssignment::from((target, Some(token_factory("F"))));

        let custom_keys = hotkey_assignment.change_keys(
            &catalog_factory(),
            custom_keys_factory("[Rhme]\nTip=Swords\n"),
        );

        assert_eq!(
            custom_keys.to_string(),
            "[Rhme]\nHotkey=F,F,F\nTip=Swords\n\n"
        );
    }

    #[test]
    fn an_ability_of_several_levels_takes_a_single_token() {
        let target = fixture::target_factory("AHhb", ButtonRole::ResearchButton);
        let hotkey_assignment = HotkeyAssignment::from((target, Some(token_factory("F"))));

        let custom_keys = hotkey_assignment.change_keys(&catalog_factory(), CustomKeys::default());

        assert_eq!(custom_keys.to_string(), "[AHhb]\nResearchhotkey=F\n\n");
    }

    #[test]
    fn a_hotkey_of_several_tokens_retains_the_count_of_its_tokens() {
        let target = fixture::target_factory("AHhb", ButtonRole::OnButton);
        let hotkey_assignment = HotkeyAssignment::from((target, Some(token_factory("F"))));
        let custom_keys = custom_keys_factory("[AHhb]\nHotkey=Q,Q\n");

        let custom_keys = hotkey_assignment.change_keys(&catalog_factory(), custom_keys);

        assert_eq!(custom_keys.to_string(), "[AHhb]\nHotkey=F,F\n\n");
    }

    #[test]
    fn the_counterparts_of_an_ability_take_its_hotkey() {
        let texts = ["Abu2", "Abu3"];
        let custom_keys = custom_keys_factory("[Abu2]\nUnhotkey=Q\n[Abu3]\nUnhotkey=Q\n");

        let hotkeys = texts.map(|text| {
            let target = fixture::target_factory(text, ButtonRole::OffButton);
            let hotkey_assignment = HotkeyAssignment::from((target, Some(token_factory("D"))));
            let custom_keys = hotkey_assignment
                .change_keys(&catalog_factory(), custom_keys.clone());
            texts.map(|text| {
                let ability_identity = AbilityIdentity::from(ObjectIdentity::new(text));
                custom_keys
                    .maybe_ability_binding(ability_identity)
                    .and_then(|binding| binding.select_button(ButtonRole::OffButton).maybe_hotkey())
            })
        });

        let expectation = Some(Hotkey::from(token_factory("D")));
        assert_eq!(hotkeys, [[expectation; 2]; 2]);
    }

    #[test]
    fn an_ability_without_a_counterpart_changes_alone() {
        let target = fixture::target_factory("AHbz", ButtonRole::OnButton);
        let hotkey_assignment = HotkeyAssignment::from((target, Some(token_factory("Y"))));
        let custom_keys = custom_keys_factory("[AHbz]\nHotkey=Q\n[AHhb]\nHotkey=W\n");

        let custom_keys = hotkey_assignment.change_keys(&catalog_factory(), custom_keys);

        let expectation = "[AHbz]\nHotkey=Y\n\n[AHhb]\nHotkey=W\n\n";
        assert_eq!(custom_keys.to_string(), expectation);
    }

    #[test]
    fn an_assignment_without_a_token_clears_the_hotkey_of_a_command() {
        let target = HotkeyTarget::from(ObjectIdentity::new("CmdStop"));
        let tokens = [Some(token_factory("X")), None];

        let texts = tokens.map(|token| {
            let custom_keys = custom_keys_factory("[CmdStop]\nHotkey=S\nButtonpos=1,0\n");
            HotkeyAssignment::from((target, token))
                .change_keys(&catalog_factory(), custom_keys)
                .to_string()
        });

        let expectation = [
            "[CmdStop]\nHotkey=X\nButtonpos=1,0\n\n",
            "[CmdStop]\nButtonpos=1,0\n\n",
        ];
        assert_eq!(texts, expectation);
    }
}
