mod effect;

use crate::hotkey::UpgradeTiers;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use effect::LayoutChange;
use keybind_core_binding::ability::{AbilityBinding, ButtonBinding};
use keybind_core_binding::command::CommandBinding;
use keybind_core_catalog::Catalog;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_grid::Coordinate;
use keybind_core_hotkey::{AbilityIdentity, ButtonRole, Hotkey};
use keybind_core_layout::GridLayout;

const BUTTON_ROLES: [ButtonRole; 3] = [
    ButtonRole::OnButton,
    ButtonRole::OffButton,
    ButtonRole::ResearchButton,
];

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct LayoutAssignment {
    layout: GridLayout,
}

impl Layer for LayoutAssignment {
    type Layer = DomainLayer;
}

impl ValueObject for LayoutAssignment {}

impl LayoutAssignment {
    pub fn change_keys(&self, catalog: &Catalog, custom_keys: CustomKeys) -> LayoutChange {
        let ability_bindings = custom_keys.ability_entries().map(|ability_entry| {
            let ability_identity = ability_entry.ability_identity();
            let ability_binding = ability_entry.ability_binding();
            let next_binding = self.change_ability(catalog, ability_identity, ability_binding);
            let change_count = BUTTON_ROLES
                .into_iter()
                .filter(|button_role| {
                    ability_binding.select_button(*button_role)
                        != next_binding.select_button(*button_role)
                })
                .count();
            (ability_identity, next_binding, change_count)
        });
        let ability_bindings = Vec::from_iter(ability_bindings);
        let command_bindings = custom_keys.command_entries().map(|command_entry| {
            let command_binding = command_entry.command_binding();
            let next_binding = self.change_command(command_binding);
            let change_count = usize::from(*command_binding != next_binding);
            (command_entry.command_identity(), next_binding, change_count)
        });
        let command_bindings = Vec::from_iter(command_bindings);
        let layout_change = LayoutChange::from((custom_keys, 0));
        let layout_change = ability_bindings.into_iter().fold(
            layout_change,
            |layout_change, (ability_identity, ability_binding, change_count)| {
                let object_identity = ability_identity.object_identity();
                layout_change.insert_binding(object_identity, ability_binding, change_count)
            },
        );
        command_bindings.into_iter().fold(
            layout_change,
            |layout_change, (command_identity, command_binding, change_count)| {
                layout_change.insert_binding(command_identity, command_binding, change_count)
            },
        )
    }

    fn change_ability(
        &self,
        catalog: &Catalog,
        ability_identity: AbilityIdentity,
        ability_binding: &AbilityBinding,
    ) -> AbilityBinding {
        let upgrade_tiers = UpgradeTiers::from((catalog, ability_identity));
        BUTTON_ROLES
            .into_iter()
            .fold(ability_binding.clone(), |ability_binding, button_role| {
                ability_binding.change_button(button_role, |button| {
                    self.change_button(upgrade_tiers, button_role, button)
                })
            })
    }

    fn change_button(
        &self,
        upgrade_tiers: UpgradeTiers,
        button_role: ButtonRole,
        button: ButtonBinding,
    ) -> ButtonBinding {
        let hotkey = self
            .maybe_replaceable_position(button.maybe_position(), button.maybe_hotkey())
            .map(|coordinate| {
                let letter = self.layout.letter(coordinate);
                match button_role {
                    ButtonRole::OnButton | ButtonRole::ResearchButton => {
                        upgrade_tiers.compose_grid_hotkey(letter)
                    }
                    ButtonRole::OffButton => Hotkey::from(letter),
                }
            });
        let hotkey = hotkey.or(button.maybe_hotkey());
        button.set_hotkey(hotkey)
    }

    fn change_command(&self, command_binding: &CommandBinding) -> CommandBinding {
        let present_hotkey = command_binding.maybe_hotkey();
        let hotkey = self
            .maybe_replaceable_position(command_binding.maybe_position(), present_hotkey)
            .map(|coordinate| Hotkey::from(self.layout.letter(coordinate)));
        command_binding
            .clone()
            .set_hotkey(hotkey.or(present_hotkey))
    }

    fn maybe_replaceable_position(
        &self,
        position: Option<Coordinate>,
        hotkey: Option<Hotkey>,
    ) -> Option<Coordinate> {
        position.filter(|_| hotkey.is_none_or(|hotkey| hotkey.has_grid_compatibility()))
    }
}

impl From<GridLayout> for LayoutAssignment {
    fn from(layout: GridLayout) -> Self {
        Self { layout }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::position::tests::fixture::custom_keys_factory;
    use alloc::string::ToString;
    use keybind_core_catalog::tests::fixture::catalog_factory;

    #[test]
    fn every_button_takes_the_letter_of_its_cell() {
        let text = "\
[AHad]
Hotkey=E
Buttonpos=2,2

[AHds]
Hotkey=D
Unhotkey=D
Buttonpos=1,2
Unbuttonpos=3,2
Researchhotkey=D
Researchbuttonpos=0,0

[CmdStop]
Hotkey=S
Buttonpos=1,0

[Rhme]
Hotkey=S,S,S
Buttonpos=0,0
";
        let layout_assignment = LayoutAssignment::from(GridLayout::default());

        let layout_change = layout_assignment
            .change_keys(&catalog_factory(), custom_keys_factory(text));

        let expectation = "\
[AHad]
Hotkey=C
Buttonpos=2,2

[AHds]
Hotkey=X
Unhotkey=V
Buttonpos=1,2
Unbuttonpos=3,2
Researchhotkey=Q
Researchbuttonpos=0,0

[CmdStop]
Hotkey=W
Buttonpos=1,0

[Rhme]
Hotkey=Q,Q,Q
Buttonpos=0,0

";
        assert_eq!(layout_change.custom_keys().to_string(), expectation);
        assert_eq!(layout_change.change_count(), 6);
    }

    #[test]
    fn a_second_assignment_of_a_layout_changes_nothing() {
        let catalog = catalog_factory();
        let layout_assignment = LayoutAssignment::from(GridLayout::default());
        let custom_keys = custom_keys_factory("[AHds]\nButtonpos=1,2\n[CmdStop]\nButtonpos=1,0\n");
        let custom_keys = layout_assignment
            .change_keys(&catalog, custom_keys)
            .custom_keys()
            .clone();

        let layout_change = layout_assignment.change_keys(&catalog, custom_keys.clone());

        assert_eq!(layout_change.change_count(), 0);
        assert_eq!(layout_change.custom_keys(), &custom_keys);
    }

    #[test]
    fn a_hotkey_that_is_no_letter_and_a_button_without_a_position_remain() {
        let text = "[AHad]\nHotkey=E\n\n[CmdStop]\nHotkey=27\nButtonpos=1,0\n\n";
        let layout_assignment = LayoutAssignment::from(GridLayout::default());

        let layout_change = layout_assignment
            .change_keys(&catalog_factory(), custom_keys_factory(text));

        assert_eq!(layout_change.custom_keys().to_string(), text);
        assert_eq!(layout_change.change_count(), 0);
    }
}
