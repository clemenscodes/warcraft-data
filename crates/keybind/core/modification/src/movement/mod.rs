mod companion;
mod displacement;

use crate::hotkey::HotkeyPolicy;
use crate::position::PositionAssignment;
pub use companion::CompanionPolicy;
pub use displacement::DisplacementPolicy;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_catalog::Catalog;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_grid::Coordinate;
use keybind_core_hotkey::{AbilityIdentity, ButtonRole};
use keybind_core_layout::GridLayout;
use keybind_core_slot::{CardContext, SlotIdentity};

const BUTTON_ROLES: [ButtonRole; 3] = [
    ButtonRole::OnButton,
    ButtonRole::OffButton,
    ButtonRole::ResearchButton,
];

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct SlotMove<'card> {
    layout: GridLayout,
    slot_identities: &'card [SlotIdentity],
    source_slot: SlotIdentity,
    target: Coordinate,
    card_context: CardContext,
    displacement_policy: DisplacementPolicy,
    companion_policy: CompanionPolicy,
    hotkey_policy: HotkeyPolicy,
}

impl Layer for SlotMove<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for SlotMove<'_> {}

impl SlotMove<'_> {
    pub fn set_card_context(self, card_context: CardContext) -> Self {
        Self {
            card_context,
            ..self
        }
    }

    pub fn set_displacement_policy(self, displacement_policy: DisplacementPolicy) -> Self {
        Self {
            displacement_policy,
            ..self
        }
    }

    pub fn set_companion_policy(self, companion_policy: CompanionPolicy) -> Self {
        Self {
            companion_policy,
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
        let target_slot = custom_keys.maybe_slot(
            self.slot_identities.iter().copied(),
            self.card_context,
            self.target,
        );
        if self.has_obstruction(&custom_keys, target_slot) {
            return custom_keys;
        }
        let source = custom_keys.maybe_position(self.source_slot, self.card_context);
        let source_companion = match self.companion_policy {
            CompanionPolicy::Escort => maybe_companion(&custom_keys, self.source_slot, source),
            CompanionPolicy::Independence => None,
        };
        let target_companion = target_slot.and_then(|slot_identity| {
            maybe_companion(&custom_keys, slot_identity, Some(self.target))
        });
        let source_slots = [Some(self.source_slot), source_companion];
        let target_slots = match self.displacement_policy {
            DisplacementPolicy::Swap => [target_slot, target_companion],
            DisplacementPolicy::Obstruction => [None, None],
        };
        let source_moves = source_slots
            .into_iter()
            .flatten()
            .map(|slot_identity| (slot_identity, self.target));
        let target_moves = target_slots
            .into_iter()
            .flatten()
            .zip(source.into_iter().cycle());
        let custom_keys = source_moves.chain(target_moves).fold(
            custom_keys,
            |custom_keys, (slot_identity, coordinate)| {
                PositionAssignment::from((self.layout, slot_identity, coordinate))
                    .set_card_context(self.card_context)
                    .set_hotkey_policy(self.hotkey_policy)
                    .change_keys(catalog, custom_keys)
            },
        );
        [Some(self.source_slot), target_slot]
            .into_iter()
            .flatten()
            .fold(custom_keys, |custom_keys, slot_identity| {
                mirror_positions(catalog, custom_keys, slot_identity)
            })
    }

    fn has_obstruction(&self, custom_keys: &CustomKeys, target_slot: Option<SlotIdentity>) -> bool {
        let source_identity = self.source_slot.object_identity();
        let Some(slot_identity) = target_slot else {
            return self.card_context == CardContext::CommandCard
                && self.slot_identities.iter().any(|slot_identity| {
                    slot_identity.object_identity() != source_identity
                        && maybe_companion(custom_keys, *slot_identity, Some(self.target)).is_some()
                });
        };
        slot_identity == self.source_slot
            || (self.displacement_policy == DisplacementPolicy::Obstruction
                && slot_identity.object_identity() != source_identity)
    }
}

impl<'card> From<(GridLayout, &'card [SlotIdentity], SlotIdentity, Coordinate)>
    for SlotMove<'card>
{
    fn from(
        (layout, slot_identities, source_slot, target): (
            GridLayout,
            &'card [SlotIdentity],
            SlotIdentity,
            Coordinate,
        ),
    ) -> Self {
        Self {
            layout,
            slot_identities,
            source_slot,
            target,
            card_context: CardContext::default(),
            displacement_policy: DisplacementPolicy::default(),
            companion_policy: CompanionPolicy::default(),
            hotkey_policy: HotkeyPolicy::default(),
        }
    }
}

fn maybe_companion(
    custom_keys: &CustomKeys,
    slot_identity: SlotIdentity,
    coordinate: Option<Coordinate>,
) -> Option<SlotIdentity> {
    let SlotIdentity::Ability { ability_identity } = slot_identity else {
        return None;
    };
    let off_state = SlotIdentity::OffState { ability_identity };
    let off_position = custom_keys.maybe_position(off_state, CardContext::CommandCard);
    (off_position.is_some() && off_position == coordinate).then_some(off_state)
}

fn mirror_positions(
    catalog: &Catalog,
    custom_keys: CustomKeys,
    slot_identity: SlotIdentity,
) -> CustomKeys {
    let SlotIdentity::Ability { ability_identity } = slot_identity else {
        return custom_keys;
    };
    let ability_binding = custom_keys
        .maybe_ability_binding(ability_identity)
        .cloned()
        .unwrap_or_default();
    let positions = BUTTON_ROLES.map(|button_role| {
        let button = ability_binding.select_button(button_role);
        (button_role, button.maybe_position())
    });
    let counterparts = catalog.ability_counterparts(ability_identity.object_identity());
    let counterparts = counterparts.iter().copied().map(AbilityIdentity::from);
    counterparts.fold(custom_keys, |custom_keys, counterpart| {
        custom_keys.change_ability(counterpart, |ability_binding| {
            positions.into_iter().fold(
                ability_binding,
                |ability_binding, (button_role, position)| {
                    ability_binding
                        .change_button(button_role, |button| button.set_position(position))
                },
            )
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::position::tests::fixture::{coordinate_factory, custom_keys_factory};
    use alloc::string::ToString;
    use keybind_core_catalog::tests::fixture::catalog_factory;
    use keybind_core_slot::tests::fixture::{ability_factory, command_factory, off_state_factory};

    mod fixture {
        use crate::movement::SlotMove;
        use crate::position::tests::fixture::coordinate_factory;
        use keybind_core_layout::GridLayout;
        use keybind_core_slot::SlotIdentity;

        pub(super) fn slot_move_factory<'card>(
            slot_identities: &'card [SlotIdentity],
            text: &str,
        ) -> SlotMove<'card> {
            let layout = GridLayout::default();
            let target = coordinate_factory(text);
            SlotMove::from((layout, slot_identities, slot_identities[0], target))
        }
    }

    const ABILITY_TEXT: &str = "\
[AHbz]
Hotkey=K
Buttonpos=1,1

[AHhb]
Hotkey=P
Buttonpos=0,0

";

    #[test]
    fn a_slot_that_moves_takes_the_letter_of_its_new_cell() {
        let slot_identities = [ability_factory("AHhb")];
        let slot_move = fixture::slot_move_factory(&slot_identities, "1,1");
        let custom_keys = custom_keys_factory("[AHhb]\nHotkey=P\nButtonpos=2,2\n");

        let custom_keys = slot_move.change_keys(&catalog_factory(), custom_keys);

        let expectation = "[AHhb]\nHotkey=S\nButtonpos=1,1\n\n";
        assert_eq!(custom_keys.to_string(), expectation);
    }

    #[test]
    fn the_policy_of_constancy_leaves_the_hotkey_as_it_is() {
        let slot_identities = [ability_factory("AHhb")];
        let slot_move = fixture::slot_move_factory(&slot_identities, "1,1")
            .set_hotkey_policy(HotkeyPolicy::Constancy);
        let custom_keys = custom_keys_factory("[AHhb]\nHotkey=P\nButtonpos=2,2\n");

        let custom_keys = slot_move.change_keys(&catalog_factory(), custom_keys);

        let expectation = "[AHhb]\nHotkey=P\nButtonpos=1,1\n\n";
        assert_eq!(custom_keys.to_string(), expectation);
    }

    #[test]
    fn the_ability_at_the_target_moves_to_the_source() {
        let slot_identities = ["AHhb", "AHbz"].map(ability_factory);
        let slot_move = fixture::slot_move_factory(&slot_identities, "1,1");
        let hotkey_policies = [HotkeyPolicy::GridLetter, HotkeyPolicy::Constancy];

        let texts = hotkey_policies.map(|hotkey_policy| {
            slot_move
                .set_hotkey_policy(hotkey_policy)
                .change_keys(&catalog_factory(), custom_keys_factory(ABILITY_TEXT))
                .to_string()
        });

        let expectation = [
            "[AHbz]\nHotkey=Q\nButtonpos=0,0\n\n[AHhb]\nHotkey=S\nButtonpos=1,1\n\n",
            "[AHbz]\nHotkey=K\nButtonpos=0,0\n\n[AHhb]\nHotkey=P\nButtonpos=1,1\n\n",
        ];
        assert_eq!(texts, expectation);
    }

    #[test]
    fn a_swap_and_its_return_restore_the_keys_of_the_layout() {
        let catalog = catalog_factory();
        let slot_identities = ["AHhb", "AHbz"].map(ability_factory);
        let text = "[AHbz]\nHotkey=S\nButtonpos=1,1\n\n[AHhb]\nHotkey=Q\nButtonpos=0,0\n\n";
        let slot_moves = ["1,1", "0,0"]
            .map(|text| fixture::slot_move_factory(&slot_identities, text));

        let custom_keys = slot_moves
            .into_iter()
            .fold(custom_keys_factory(text), |custom_keys, slot_move| {
                slot_move.change_keys(&catalog, custom_keys)
            });

        assert_eq!(custom_keys.to_string(), text);
    }

    #[test]
    fn a_slot_without_a_position_leaves_the_ability_at_the_target_in_its_cell() {
        let slot_identities = ["AHds", "AHbz"].map(ability_factory);
        let slot_move = fixture::slot_move_factory(&slot_identities, "1,1");
        let custom_keys = custom_keys_factory("[AHbz]\nHotkey=K\nButtonpos=1,1\n");

        let custom_keys = slot_move.change_keys(&catalog_factory(), custom_keys);

        let expectation = "\
[AHbz]
Hotkey=K
Buttonpos=1,1

[AHds]
Hotkey=S
Buttonpos=1,1

";
        assert_eq!(custom_keys.to_string(), expectation);
    }

    #[test]
    fn a_move_onto_the_cell_of_the_slot_changes_nothing() {
        let slot_identities = ["AHhb", "AHbz"].map(ability_factory);
        let slot_move = fixture::slot_move_factory(&slot_identities, "0,0");

        let custom_keys = slot_move
            .change_keys(&catalog_factory(), custom_keys_factory(ABILITY_TEXT));

        assert_eq!(custom_keys.to_string(), ABILITY_TEXT);
    }

    #[test]
    fn the_policy_of_obstruction_lets_no_slot_into_the_cell_of_another() {
        let slot_identities = ["AHhb", "AHbz"].map(ability_factory);
        let slot_move = fixture::slot_move_factory(&slot_identities, "1,1")
            .set_displacement_policy(DisplacementPolicy::Obstruction);

        let custom_keys = slot_move
            .change_keys(&catalog_factory(), custom_keys_factory(ABILITY_TEXT));

        assert_eq!(custom_keys.to_string(), ABILITY_TEXT);
    }

    #[test]
    fn the_policy_of_obstruction_lets_an_off_state_into_the_cell_of_its_ability() {
        let slot_identities = [off_state_factory("AHds"), ability_factory("AHds")];
        let slot_move = fixture::slot_move_factory(&slot_identities, "1,2")
            .set_displacement_policy(DisplacementPolicy::Obstruction)
            .set_hotkey_policy(HotkeyPolicy::Constancy);
        let custom_keys = custom_keys_factory("[AHds]\nButtonpos=1,2\nUnbuttonpos=3,0\n");

        let custom_keys = slot_move.change_keys(&catalog_factory(), custom_keys);

        let expectation = "[AHds]\nButtonpos=1,2\nUnbuttonpos=1,2\n\n";
        assert_eq!(custom_keys.to_string(), expectation);
    }

    #[test]
    fn the_off_state_of_another_ability_obstructs_a_move() {
        let slot_identities = ["AHhb", "AHds"].map(ability_factory);
        let slot_move = fixture::slot_move_factory(&slot_identities, "3,0");
        let text = "[AHds]\nButtonpos=1,2\nUnbuttonpos=3,0\n\n[AHhb]\nButtonpos=0,0\n\n";

        let custom_keys = slot_move.change_keys(&catalog_factory(), custom_keys_factory(text));

        assert_eq!(custom_keys.to_string(), text);
    }

    #[test]
    fn the_off_state_in_the_cell_of_its_ability_moves_with_it_under_the_policy_of_escort() {
        let slot_identities = [ability_factory("AHds")];
        let slot_move = fixture::slot_move_factory(&slot_identities, "0,1");
        let text = "[AHds]\nButtonpos=1,2\nUnbuttonpos=1,2\n\n";
        let companion_policies = [CompanionPolicy::Escort, CompanionPolicy::Independence];

        let texts = companion_policies.map(|companion_policy| {
            slot_move
                .set_companion_policy(companion_policy)
                .change_keys(&catalog_factory(), custom_keys_factory(text))
                .to_string()
        });

        let expectation = [
            "[AHds]\nHotkey=A\nUnhotkey=A\nButtonpos=0,1\nUnbuttonpos=0,1\n\n",
            "[AHds]\nHotkey=A\nButtonpos=0,1\nUnbuttonpos=1,2\n\n",
        ];
        assert_eq!(texts, expectation);
    }

    #[test]
    fn the_off_state_of_the_ability_at_the_target_moves_with_it() {
        let slot_identities = ["AHhb", "AHds"].map(ability_factory);
        let slot_move = fixture::slot_move_factory(&slot_identities, "1,2");
        let text = "[AHds]\nButtonpos=1,2\nUnbuttonpos=1,2\n\n[AHhb]\nButtonpos=0,0\n\n";

        let custom_keys = slot_move.change_keys(&catalog_factory(), custom_keys_factory(text));

        let expectation = "\
[AHds]
Hotkey=Q
Unhotkey=Q
Buttonpos=0,0
Unbuttonpos=0,0

[AHhb]
Hotkey=X
Buttonpos=1,2

";
        assert_eq!(custom_keys.to_string(), expectation);
    }

    #[test]
    fn a_move_in_a_research_menu_changes_the_research_buttons_alone() {
        let slot_identities = [ability_factory("AHhb")];
        let slot_move = fixture::slot_move_factory(&slot_identities, "1,0")
            .set_card_context(CardContext::ResearchMenu);
        let text = "[AHhb]\nButtonpos=0,2\nResearchbuttonpos=0,0\n\n";

        let custom_keys = slot_move.change_keys(&catalog_factory(), custom_keys_factory(text));

        let expectation = "[AHhb]\nButtonpos=0,2\nResearchhotkey=W\nResearchbuttonpos=1,0\n\n";
        assert_eq!(custom_keys.to_string(), expectation);
    }

    #[test]
    fn a_command_moves_with_its_off_position() {
        let slot_identities = [command_factory("CmdStop")];
        let slot_move = fixture::slot_move_factory(&slot_identities, "3,1");
        let custom_keys = custom_keys_factory("[CmdStop]\nHotkey=S\nButtonpos=1,0\n");

        let custom_keys = slot_move.change_keys(&catalog_factory(), custom_keys);

        let expectation = "[CmdStop]\nHotkey=F\nButtonpos=3,1\nUnbuttonpos=3,1\n\n";
        assert_eq!(custom_keys.to_string(), expectation);
    }

    #[test]
    fn the_counterparts_of_an_ability_take_its_position() {
        let slot_identities = [ability_factory("Abu3")];
        let slot_move = fixture::slot_move_factory(&slot_identities, "2,1");
        let text = "[Abu2]\nButtonpos=0,0\n\n[Abu3]\nButtonpos=0,0\n\n";

        let custom_keys = slot_move.change_keys(&catalog_factory(), custom_keys_factory(text));

        let position = custom_keys
            .maybe_position(ability_factory("Abu2"), CardContext::CommandCard);
        assert_eq!(position, Some(coordinate_factory("2,1")));
    }
}
