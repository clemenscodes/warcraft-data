use crate::hotkey::{HotkeyPolicy, UpgradeTiers};
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_catalog::Catalog;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_grid::Coordinate;
use keybind_core_hotkey::{ButtonRole, Hotkey};
use keybind_core_layout::GridLayout;
use keybind_core_slot::{CardContext, SlotIdentity};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct PositionAssignment {
    layout: GridLayout,
    slot_identity: SlotIdentity,
    coordinate: Coordinate,
    card_context: CardContext,
    hotkey_policy: HotkeyPolicy,
}

impl Layer for PositionAssignment {
    type Layer = DomainLayer;
}

impl ValueObject for PositionAssignment {}

impl PositionAssignment {
    pub fn set_card_context(self, card_context: CardContext) -> Self {
        Self {
            card_context,
            ..self
        }
    }

    pub fn set_hotkey_policy(self, hotkey_policy: HotkeyPolicy) -> Self {
        Self {
            hotkey_policy,
            ..self
        }
    }

    pub fn change_keys(&self, catalog: &Catalog, custom_keys: CustomKeys) -> CustomKeys {
        let letter = self.layout.letter(self.coordinate);
        let position = Some(self.coordinate);
        let (ability_identity, button_role, grid_hotkey) = match self.slot_identity {
            SlotIdentity::Ability { ability_identity } => {
                let button_role = match self.card_context {
                    CardContext::CommandCard => ButtonRole::OnButton,
                    CardContext::ResearchMenu => ButtonRole::ResearchButton,
                };
                let upgrade_tiers = UpgradeTiers::from((catalog, ability_identity));
                let grid_hotkey = upgrade_tiers.compose_grid_hotkey(letter);
                (ability_identity, button_role, grid_hotkey)
            }
            SlotIdentity::OffState { ability_identity } => {
                let grid_hotkey = Hotkey::from(letter);
                (ability_identity, ButtonRole::OffButton, grid_hotkey)
            }
            SlotIdentity::Command { command_identity } => {
                return custom_keys.change_command(command_identity, |command_binding| {
                    let present_hotkey = command_binding.maybe_hotkey();
                    let hotkey = self.select_hotkey(present_hotkey, Hotkey::from(letter));
                    command_binding
                        .set_position(position)
                        .set_off_position(position)
                        .set_hotkey(hotkey)
                });
            }
        };
        custom_keys.change_ability(ability_identity, |ability_binding| {
            ability_binding.change_button(button_role, |button| {
                let hotkey = self.select_hotkey(button.maybe_hotkey(), grid_hotkey);
                button.set_position(position).set_hotkey(hotkey)
            })
        })
    }

    fn select_hotkey(&self, present_hotkey: Option<Hotkey>, grid_hotkey: Hotkey) -> Option<Hotkey> {
        match self.hotkey_policy {
            HotkeyPolicy::GridLetter => Some(grid_hotkey),
            HotkeyPolicy::Constancy => present_hotkey,
        }
    }
}

impl From<(GridLayout, SlotIdentity, Coordinate)> for PositionAssignment {
    fn from((layout, slot_identity, coordinate): (GridLayout, SlotIdentity, Coordinate)) -> Self {
        Self {
            layout,
            slot_identity,
            coordinate,
            card_context: CardContext::default(),
            hotkey_policy: HotkeyPolicy::default(),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use alloc::string::ToString;
    use fixture::{coordinate_factory, custom_keys_factory};
    use keybind_core_catalog::tests::fixture::catalog_factory;
    use keybind_core_slot::tests::fixture::ability_factory;

    pub(crate) mod fixture {
        use keybind_core_catalog::tests::fixture::catalog_factory;
        use keybind_core_custom_keys::CustomKeys;
        use keybind_core_grid::Coordinate;

        pub(crate) fn custom_keys_factory(text: &str) -> CustomKeys {
            CustomKeys::from((&catalog_factory(), text))
        }

        pub(crate) fn coordinate_factory(text: &str) -> Coordinate {
            text.parse().unwrap()
        }
    }

    #[test]
    fn an_upgrade_takes_the_letter_of_its_cell_for_every_tier() {
        let slot_identity = ability_factory("Rhme");
        let coordinate = coordinate_factory("1,1");
        let custom_keys = custom_keys_factory("[Rhme]\nHotkey=Q,Q,Q\nButtonpos=0,0\n");
        let position_assignment = PositionAssignment::from((
            GridLayout::default(),
            slot_identity,
            coordinate,
        ));

        let custom_keys = position_assignment.change_keys(&catalog_factory(), custom_keys);

        let expectation = "[Rhme]\nHotkey=S,S,S\nButtonpos=1,1\n\n";
        assert_eq!(custom_keys.to_string(), expectation);
    }
}
