#![no_std]

extern crate alloc;

mod identity;
mod layout;
mod parser;

use alloc::collections::{BTreeMap, btree_map};
use core::fmt;
use domain_driven_design_application::aggregate_root::AggregateRoot;
use domain_driven_design_application::entity::Entity;
use domain_driven_design_application::layer::{DomainLayer, Layer};
pub use identity::CustomKeysIdentity;
use keybind_core_binding::ability::{AbilityBinding, AbilityEntry, ButtonBinding};
use keybind_core_binding::command::{CommandBinding, CommandEntry};
use keybind_core_binding::{Binding, BindingEntry, SystemBinding};
use keybind_core_grid::Coordinate;
use keybind_core_hotkey::{AbilityIdentity, ButtonRole, Hotkey, HotkeyToken, VirtualKey};
use keybind_core_identity::ObjectIdentity;
use keybind_core_key::KeyCode;
use keybind_core_layout::GridLayout;
use keybind_core_slot::{CardContext, SlotIdentity};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CustomKeys {
    identity: CustomKeysIdentity,
    bindings: BTreeMap<ObjectIdentity, Binding>,
}

impl Layer for CustomKeys {
    type Layer = DomainLayer;
}

impl Entity for CustomKeys {
    type Identity = CustomKeysIdentity;

    fn identity(&self) -> &Self::Identity {
        &self.identity
    }
}

impl AggregateRoot for CustomKeys {}

impl CustomKeys {
    pub fn maybe_binding(&self, object_identity: ObjectIdentity) -> Option<&Binding> {
        self.bindings.get(&object_identity)
    }

    pub fn maybe_ability_binding(
        &self,
        ability_identity: AbilityIdentity,
    ) -> Option<&AbilityBinding> {
        self.maybe_binding(ability_identity.object_identity())
            .and_then(Binding::maybe_ability_binding)
    }

    pub fn maybe_command_binding(
        &self,
        command_identity: ObjectIdentity,
    ) -> Option<&CommandBinding> {
        self.maybe_binding(command_identity)
            .and_then(Binding::maybe_command_binding)
    }

    pub fn maybe_system_binding(&self, section: ObjectIdentity) -> Option<&SystemBinding> {
        self.maybe_binding(section)
            .and_then(Binding::maybe_system_binding)
    }

    pub fn binding_entries(&self) -> impl Iterator<Item = BindingEntry<'_>> {
        self.bindings
            .iter()
            .map(|(object_identity, binding)| BindingEntry::from((*object_identity, binding)))
    }

    pub fn ability_entries(&self) -> impl Iterator<Item = AbilityEntry<'_>> {
        self.binding_entries()
            .filter_map(|binding_entry| binding_entry.maybe_ability_entry())
    }

    pub fn command_entries(&self) -> impl Iterator<Item = CommandEntry<'_>> {
        self.binding_entries()
            .filter_map(|binding_entry| binding_entry.maybe_command_entry())
    }

    pub fn maybe_position(
        &self,
        slot_identity: SlotIdentity,
        card_context: CardContext,
    ) -> Option<Coordinate> {
        self.resolve_slot(
            slot_identity,
            card_context,
            ButtonBinding::maybe_position,
            CommandBinding::maybe_position,
        )
    }

    pub fn maybe_token(
        &self,
        slot_identity: SlotIdentity,
        card_context: CardContext,
        grid_layout: &GridLayout,
    ) -> Option<HotkeyToken> {
        let coordinate = self.maybe_position(slot_identity, card_context)?;
        let maybe_hotkey = self.resolve_slot(
            slot_identity,
            card_context,
            ButtonBinding::maybe_hotkey,
            CommandBinding::maybe_hotkey,
        );
        match maybe_hotkey {
            Some(hotkey) => hotkey.maybe_first_token(),
            None => Some(HotkeyToken::from(grid_layout.letter(coordinate))),
        }
    }

    pub fn maybe_slot(
        &self,
        slot_identities: impl IntoIterator<Item = SlotIdentity>,
        card_context: CardContext,
        coordinate: Coordinate,
    ) -> Option<SlotIdentity> {
        let mut slot_identities = slot_identities.into_iter();
        slot_identities.find(|slot_identity| {
            self.maybe_position(*slot_identity, card_context) == Some(coordinate)
        })
    }

    pub fn insert_binding(
        self,
        object_identity: ObjectIdentity,
        binding: impl Into<Binding>,
    ) -> Self {
        let binding = binding.into();
        self.replace_binding(object_identity, |_| Some(binding))
    }

    pub fn change_ability(
        self,
        ability_identity: AbilityIdentity,
        change: impl FnOnce(AbilityBinding) -> AbilityBinding,
    ) -> Self {
        self.replace_binding(ability_identity.object_identity(), |base| {
            let ability_binding = match base {
                Some(Binding::Ability { ability_binding }) => *ability_binding,
                Some(Binding::Command { .. } | Binding::System { .. }) | None => {
                    AbilityBinding::default()
                }
            };
            Some(Binding::from(change(ability_binding)))
        })
    }

    pub fn change_command(
        self,
        command_identity: ObjectIdentity,
        change: impl FnOnce(CommandBinding) -> CommandBinding,
    ) -> Self {
        self.replace_binding(command_identity, |base| {
            let command_binding = match base {
                Some(Binding::Command { command_binding }) => command_binding,
                Some(Binding::Ability { .. } | Binding::System { .. }) | None => {
                    CommandBinding::default()
                }
            };
            Some(Binding::from(change(command_binding)))
        })
    }

    pub fn set_system_hotkey(self, section: ObjectIdentity, key_code: KeyCode) -> Self {
        let virtual_key = VirtualKey::from(key_code);
        self.replace_virtual_key(section, virtual_key)
    }

    pub fn swap_system_hotkeys(self, source: ObjectIdentity, target: ObjectIdentity) -> Self {
        let source_key = self.resolve_virtual_key(source);
        let target_key = self.resolve_virtual_key(target);
        self.replace_virtual_key(source, target_key)
            .replace_virtual_key(target, source_key)
    }

    pub fn overlay_base(self, base: Self) -> Self {
        self.into_iter()
            .fold(base, |custom_keys, (object_identity, binding)| {
                custom_keys
                    .replace_binding(object_identity, |base| Some(binding.overlay_base(base)))
            })
    }

    fn resolve_slot<Value>(
        &self,
        slot_identity: SlotIdentity,
        card_context: CardContext,
        button_value: impl FnOnce(&ButtonBinding) -> Option<Value>,
        command_value: impl FnOnce(&CommandBinding) -> Option<Value>,
    ) -> Option<Value> {
        let (ability_identity, button_role) = match slot_identity {
            SlotIdentity::Ability { ability_identity } => {
                let button_role = match card_context {
                    CardContext::CommandCard => ButtonRole::OnButton,
                    CardContext::ResearchMenu => ButtonRole::ResearchButton,
                };
                (ability_identity, button_role)
            }
            SlotIdentity::OffState { ability_identity } => {
                (ability_identity, ButtonRole::OffButton)
            }
            SlotIdentity::Command { command_identity } => {
                return self
                    .maybe_command_binding(command_identity)
                    .and_then(command_value);
            }
        };
        self.maybe_ability_binding(ability_identity)
            .map(|ability_binding| ability_binding.select_button(button_role))
            .and_then(button_value)
    }

    fn resolve_virtual_key(&self, section: ObjectIdentity) -> VirtualKey {
        match self
            .maybe_system_binding(section)
            .map(SystemBinding::hotkey)
        {
            Some(Hotkey::VirtualKey { virtual_key }) => virtual_key,
            _ => VirtualKey::default(),
        }
    }

    fn replace_virtual_key(self, section: ObjectIdentity, virtual_key: VirtualKey) -> Self {
        let hotkey = Hotkey::from(virtual_key);
        self.replace_binding(section, |base| match base {
            Some(Binding::System { system_binding }) => {
                Some(Binding::from(system_binding.set_hotkey(hotkey)))
            }
            Some(Binding::Ability { .. } | Binding::Command { .. }) | None => base,
        })
    }

    fn replace_binding(
        self,
        object_identity: ObjectIdentity,
        replacement: impl FnOnce(Option<Binding>) -> Option<Binding>,
    ) -> Self {
        let Self {
            identity,
            mut bindings,
        } = self;
        let (object_identity, base) = match bindings.remove_entry(&object_identity) {
            Some((object_identity, binding)) => (object_identity, Some(binding)),
            None => (object_identity, None),
        };
        let binding = replacement(base);
        bindings.extend(binding.map(|binding| (object_identity, binding)));
        Self { identity, bindings }
    }
}

impl From<BTreeMap<ObjectIdentity, Binding>> for CustomKeys {
    fn from(bindings: BTreeMap<ObjectIdentity, Binding>) -> Self {
        let identity = CustomKeysIdentity;
        Self { identity, bindings }
    }
}

impl FromIterator<(ObjectIdentity, Binding)> for CustomKeys {
    fn from_iter<Entries: IntoIterator<Item = (ObjectIdentity, Binding)>>(
        entries: Entries,
    ) -> Self {
        Self::from(BTreeMap::from_iter(entries))
    }
}

impl IntoIterator for CustomKeys {
    type Item = (ObjectIdentity, Binding);
    type IntoIter = btree_map::IntoIter<ObjectIdentity, Binding>;

    fn into_iter(self) -> Self::IntoIter {
        self.bindings.into_iter()
    }
}

impl fmt::Display for CustomKeys {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.binding_entries()
            .try_for_each(|binding_entry| write!(formatter, "{binding_entry}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;
    use alloc::string::ToString;
    use alloc::vec::Vec;
    use keybind_core_grid::{Column, Row};

    mod fixture {
        use crate::CustomKeys;
        use keybind_core_binding::Binding;
        use keybind_core_binding::ability::{AbilityBinding, ButtonBinding};
        use keybind_core_binding::command::CommandBinding;
        use keybind_core_binding::section::{Section, SectionKind};
        use keybind_core_catalog::tests::fixture::catalog_factory;
        use keybind_core_grid::Coordinate;
        use keybind_core_hotkey::{AbilityIdentity, ButtonRole, Hotkey, HotkeyToken};
        use keybind_core_identity::ObjectIdentity;
        use keybind_core_slot::SlotIdentity;
        use keybind_core_system_hotkey::SystemHotkeyClass;

        pub const ABILITY: ObjectIdentity = ObjectIdentity::new("AHhb");
        pub const COMMAND: ObjectIdentity = ObjectIdentity::new("CmdMove");
        pub const SYSTEM: ObjectIdentity = ObjectIdentity::new("itm1");

        pub const TEXT: &str = "[AHhb]
Hotkey=Q
Unhotkey=W
Buttonpos=0,2
Unbuttonpos=1,2
Researchbuttonpos=3,0
Tip=Holy Light

[CmdMove]
Hotkey=M
Buttonpos=1,2

[Ctr1]
Hotkey=49
CtrlGroupCommand=1

[itm1]
Hotkey=9
GameCommand=1

";

        pub fn custom_keys_factory(text: &str) -> CustomKeys {
            let catalog = catalog_factory();
            CustomKeys::from((&catalog, text))
        }

        pub fn ability_identity_factory(text: &'static str) -> AbilityIdentity {
            AbilityIdentity::from(ObjectIdentity::new(text))
        }

        pub fn slot_identities_factory() -> [SlotIdentity; 3] {
            let ability_identity = AbilityIdentity::from(ABILITY);
            let command_identity = COMMAND;
            [
                SlotIdentity::Ability { ability_identity },
                SlotIdentity::OffState { ability_identity },
                SlotIdentity::Command { command_identity },
            ]
        }

        pub fn ability_factory(text: &str) -> AbilityBinding {
            let button = ButtonBinding::default().set_hotkey(Some(hotkey_factory(text)));
            AbilityBinding::default().set_button(ButtonRole::OnButton, button)
        }

        pub fn command_factory(text: &str) -> CommandBinding {
            CommandBinding::default().set_hotkey(Some(hotkey_factory(text)))
        }

        pub fn system_factory() -> Binding {
            let class = SystemHotkeyClass::Game;
            let section = Section::from(SectionKind::System { class });
            Binding::from(&section)
        }

        pub fn hotkey_factory(text: &str) -> Hotkey {
            text.parse().unwrap()
        }

        pub fn token_factory(text: &str) -> HotkeyToken {
            text.parse().unwrap()
        }

        pub fn coordinate_factory(text: &str) -> Coordinate {
            text.parse().unwrap()
        }
    }

    #[test]
    fn a_file_reads_as_the_text_it_is_made_of() {
        let custom_keys = fixture::custom_keys_factory(fixture::TEXT);

        let text = custom_keys.to_string();

        assert_eq!(text, fixture::TEXT);
        assert_eq!(custom_keys.identity(), &CustomKeysIdentity);
    }

    #[test]
    fn the_default_file_is_empty() {
        let custom_keys = CustomKeys::default();

        let text = custom_keys.to_string();

        assert_eq!(text, "");
        assert_eq!(custom_keys.binding_entries().next(), None);
        assert_eq!(custom_keys, fixture::custom_keys_factory(""));
    }

    #[test]
    fn an_object_has_a_binding_of_its_kind_alone() {
        let custom_keys = fixture::custom_keys_factory(fixture::TEXT);
        let object_identities = [fixture::ABILITY, fixture::COMMAND, fixture::SYSTEM];

        let ability_bindings = object_identities
            .map(AbilityIdentity::from)
            .map(|ability_identity| custom_keys.maybe_ability_binding(ability_identity));

        let command_bindings = object_identities
            .map(|object_identity| custom_keys.maybe_command_binding(object_identity));
        let system_bindings = object_identities
            .map(|object_identity| custom_keys.maybe_system_binding(object_identity));
        assert!(matches!(ability_bindings, [Some(_), None, None]));
        assert!(matches!(command_bindings, [None, Some(_), None]));
        assert!(matches!(system_bindings, [None, None, Some(_)]));
    }

    #[test]
    fn the_entries_are_in_the_order_of_their_identities() {
        let text = "[Ahrp]\n[CmdStop]\n[AHhb]\n[CmdAttack]\n[AHbz]\n[itm1]\n[CmdMove]";
        let custom_keys = fixture::custom_keys_factory(text);

        let ability_entries = custom_keys.ability_entries();

        let ability_texts = ability_entries.map(|entry| entry.ability_identity().text());
        let command_entries = custom_keys.command_entries();
        let command_texts = command_entries.map(|entry| entry.command_identity().text());
        assert_eq!(Vec::from_iter(ability_texts), ["AHbz", "AHhb", "Ahrp"]);
        assert_eq!(
            Vec::from_iter(command_texts),
            ["CmdAttack", "CmdMove", "CmdStop"]
        );
    }

    #[test]
    fn a_slot_has_the_position_of_its_button_in_the_context_of_its_card() {
        let custom_keys = fixture::custom_keys_factory(fixture::TEXT);
        let slot_identities = fixture::slot_identities_factory();

        let command_positions = slot_identities.map(|slot_identity| {
            custom_keys.maybe_position(slot_identity, CardContext::CommandCard)
        });

        let research_positions = slot_identities.map(|slot_identity| {
            custom_keys.maybe_position(slot_identity, CardContext::ResearchMenu)
        });
        assert_eq!(
            command_positions,
            ["0,2", "1,2", "1,2"].map(|text| Some(fixture::coordinate_factory(text)))
        );
        assert_eq!(
            research_positions,
            ["3,0", "1,2", "1,2"].map(|text| Some(fixture::coordinate_factory(text)))
        );
    }

    #[test]
    fn a_slot_without_a_binding_has_no_position() {
        let custom_keys = CustomKeys::default();
        let slot_identities = fixture::slot_identities_factory();

        let positions = slot_identities.map(|slot_identity| {
            custom_keys.maybe_position(slot_identity, CardContext::CommandCard)
        });

        assert_eq!(positions, [None, None, None]);
    }

    #[test]
    fn the_token_of_a_slot_is_the_first_token_of_its_hotkey() {
        let text = "[AHhb]\nHotkey=T,Y\nUnhotkey=C\nResearchhotkey=R\nButtonpos=0,0\nUnbuttonpos=0,0\nResearchbuttonpos=0,0\n[CmdMove]\nHotkey=M\nButtonpos=0,0";
        let custom_keys = fixture::custom_keys_factory(text);
        let grid_layout = GridLayout::default();
        let slot_identities = fixture::slot_identities_factory();

        let command_tokens = slot_identities.map(|slot_identity| {
            custom_keys.maybe_token(slot_identity, CardContext::CommandCard, &grid_layout)
        });

        let research_tokens = slot_identities.map(|slot_identity| {
            custom_keys.maybe_token(slot_identity, CardContext::ResearchMenu, &grid_layout)
        });
        assert_eq!(
            command_tokens,
            ["T", "C", "M"].map(|text| Some(fixture::token_factory(text)))
        );
        assert_eq!(
            research_tokens,
            ["R", "C", "M"].map(|text| Some(fixture::token_factory(text)))
        );
    }

    #[test]
    fn a_slot_without_a_hotkey_has_the_letter_of_its_cell() {
        let text = "[AHhb]\nButtonpos=0,0\nUnbuttonpos=3,2\n[CmdMove]\nButtonpos=2,1";
        let custom_keys = fixture::custom_keys_factory(text);
        let grid_layout = GridLayout::default();
        let slot_identities = fixture::slot_identities_factory();

        let tokens = slot_identities.map(|slot_identity| {
            custom_keys.maybe_token(slot_identity, CardContext::CommandCard, &grid_layout)
        });

        assert_eq!(
            tokens,
            ["Q", "V", "D"].map(|text| Some(fixture::token_factory(text)))
        );
    }

    #[test]
    fn a_slot_without_a_position_or_a_known_key_has_no_token() {
        let text = "[AHhb]\nHotkey=T\n[CmdMove]\nHotkey=512\nButtonpos=0,0";
        let custom_keys = fixture::custom_keys_factory(text);
        let grid_layout = GridLayout::default();
        let slot_identities = fixture::slot_identities_factory();

        let tokens = slot_identities.map(|slot_identity| {
            custom_keys.maybe_token(slot_identity, CardContext::CommandCard, &grid_layout)
        });

        assert_eq!(tokens, [None, None, None]);
    }

    #[test]
    fn the_first_slot_with_a_position_is_the_slot_of_the_cell() {
        let custom_keys = fixture::custom_keys_factory(fixture::TEXT);
        let slot_identities = fixture::slot_identities_factory();
        let coordinates = ["1,2", "0,0"].map(fixture::coordinate_factory);

        let slots = coordinates.map(|coordinate| {
            custom_keys.maybe_slot(slot_identities, CardContext::CommandCard, coordinate)
        });

        let [_, off_state, _] = slot_identities;
        assert_eq!(slots, [Some(off_state), None]);
    }

    #[test]
    fn a_binding_replaces_the_binding_of_its_object() {
        let ability_binding = fixture::ability_factory("W");
        let custom_keys = CustomKeys::default()
            .insert_binding(fixture::ABILITY, fixture::ability_factory("Q"))
            .insert_binding(fixture::COMMAND, fixture::command_factory("A"))
            .insert_binding(fixture::SYSTEM, fixture::system_factory());

        let custom_keys = custom_keys.insert_binding(fixture::ABILITY, ability_binding);

        let expectation = "[AHhb]\nHotkey=W\n\n[CmdMove]\nHotkey=A\n\n[itm1]\nHotkey=0\nGameCommand=1\n\n";
        assert_eq!(custom_keys.to_string(), expectation);
    }

    #[test]
    fn an_object_in_another_case_leaves_the_header_of_its_section() {
        let custom_keys = fixture::custom_keys_factory("[AHhb]\nHotkey=Q");
        let ability_identity = fixture::ability_identity_factory("ahhb");

        let custom_keys = custom_keys
            .change_ability(ability_identity, |_| fixture::ability_factory("W"));

        assert_eq!(custom_keys.to_string(), "[AHhb]\nHotkey=W\n\n");
    }

    #[test]
    fn a_change_of_an_ability_receives_its_binding_or_the_default_one() {
        let custom_keys = fixture::custom_keys_factory("[AHhb]\nHotkey=Q\n[CmdMove]\nHotkey=M");
        let ability_identities = ["AHhb", "AHbz", "CmdMove"].map(fixture::ability_identity_factory);

        let custom_keys = ability_identities.into_iter().fold(
            custom_keys,
            |custom_keys, ability_identity| {
                custom_keys.change_ability(ability_identity, |ability_binding| {
                    let tip = String::from("Holy Light");
                    ability_binding
                        .change_button(ButtonRole::OnButton, |button| button.set_tip(Some(tip)))
                })
            },
        );

        let expectation = "[AHbz]\nTip=Holy Light\n\n[AHhb]\nHotkey=Q\nTip=Holy Light\n\n[CmdMove]\nTip=Holy Light\n\n";
        assert_eq!(custom_keys.to_string(), expectation);
    }

    #[test]
    fn a_change_of_a_command_receives_its_binding_or_the_default_one() {
        let custom_keys = fixture::custom_keys_factory("[AHhb]\nHotkey=Q\n[CmdMove]\nHotkey=M");
        let command_identities = ["CmdMove", "CmdStop", "AHhb"].map(ObjectIdentity::new);
        let position = Coordinate::from((Column::LeftCenter, Row::Middle));

        let custom_keys = command_identities.into_iter().fold(
            custom_keys,
            |custom_keys, command_identity| {
                custom_keys.change_command(command_identity, |command_binding| {
                    command_binding.set_position(Some(position))
                })
            },
        );

        let expectation = "[AHhb]\nButtonpos=1,1\n\n[CmdMove]\nHotkey=M\nButtonpos=1,1\n\n[CmdStop]\nButtonpos=1,1\n\n";
        assert_eq!(custom_keys.to_string(), expectation);
    }

    #[test]
    fn a_system_hotkey_changes_only_where_its_section_exists() {
        let custom_keys = fixture::custom_keys_factory("[AHhb]\nHotkey=Q\n[itm1]\nHotkey=9");
        let key_code = KeyCode::try_from(65).unwrap();
        let sections = ["itm1", "itm2", "AHhb"].map(ObjectIdentity::new);

        let custom_keys = sections
            .into_iter()
            .fold(custom_keys, |custom_keys, section| {
                custom_keys.set_system_hotkey(section, key_code)
            });

        let expectation = "[AHhb]\nHotkey=Q\n\n[itm1]\nHotkey=65\nGameCommand=1\n\n";
        assert_eq!(custom_keys.to_string(), expectation);
    }

    #[test]
    fn two_system_hotkeys_swap_their_keys() {
        let custom_keys = fixture::custom_keys_factory("[Ctr1]\nHotkey=9\n[Ctr2]\nHotkey=49");
        let [source, target] = ["Ctr1", "Ctr2"].map(ObjectIdentity::new);

        let custom_keys = custom_keys.swap_system_hotkeys(source, target);

        let expectation = "[Ctr1]\nHotkey=49\nCtrlGroupCommand=1\n\n[Ctr2]\nHotkey=9\nCtrlGroupCommand=1\n\n";
        assert_eq!(custom_keys.to_string(), expectation);
    }

    #[test]
    fn a_swap_with_an_absent_section_leaves_the_code_zero() {
        let custom_keys = fixture::custom_keys_factory("[Ctr1]\nHotkey=9");
        let [source, target] = ["Ctr1", "Ctr2"].map(ObjectIdentity::new);

        let custom_keys = custom_keys.swap_system_hotkeys(source, target);

        let expectation = "[Ctr1]\nHotkey=0\nCtrlGroupCommand=1\n\n";
        assert_eq!(custom_keys.to_string(), expectation);
    }

    #[test]
    fn an_overlay_replaces_the_values_of_a_base_and_leaves_the_others() {
        let base = fixture::custom_keys_factory(
            "[AHhb]\nHotkey=Q\nUnhotkey=W\n[CmdMove]\nHotkey=A\n[CmdStop]\nHotkey=S\n[Ctr1]\nHotkey=49",
        );
        let overlay = fixture::custom_keys_factory(
            "[AHhb]\nUnhotkey=C\nButtonpos=2,1\n[AHbz]\nHotkey=E\n[CmdMove]\nHotkey=G\n[Ctr1]\nHotkey=186",
        );

        let custom_keys = overlay.overlay_base(base);

        let expectation = "[AHbz]\nHotkey=E\n\n[AHhb]\nHotkey=Q\nUnhotkey=C\nButtonpos=2,1\n\n[CmdMove]\nHotkey=G\n\n[CmdStop]\nHotkey=S\n\n[Ctr1]\nHotkey=186\nCtrlGroupCommand=1\n\n";
        assert_eq!(custom_keys.to_string(), expectation);
    }

    #[test]
    fn the_overlay_of_an_ability_leaves_a_system_hotkey_as_it_is() {
        let base = fixture::custom_keys_factory("[itm1]\nHotkey=27");
        let ability_binding = fixture::ability_factory("Q");
        let overlay = CustomKeys::default().insert_binding(fixture::SYSTEM, ability_binding);

        let custom_keys = overlay.overlay_base(base.clone());

        assert_eq!(custom_keys, base);
    }

    #[test]
    fn a_file_is_made_of_the_entries_of_another() {
        let custom_keys = fixture::custom_keys_factory(fixture::TEXT);

        let entries = custom_keys.clone().into_iter();

        assert_eq!(CustomKeys::from_iter(entries), custom_keys);
    }
}
