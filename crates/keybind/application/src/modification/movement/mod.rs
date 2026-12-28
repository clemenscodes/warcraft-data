mod companion;
mod displacement;

use crate::catalog::Catalog;
use crate::coordinate::Coordinate;
use crate::custom_keys::CustomKeys;
use crate::layout::GridLayout;
use crate::modification::hotkey::HotkeyPolicy;
use crate::slot::{CardContext, SlotIdentity};
pub use companion::CompanionPolicy;
pub use displacement::DisplacementPolicy;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct SlotMove<'card> {
    grid_layout: GridLayout,
    slot_identities: &'card [SlotIdentity],
    source_slot: SlotIdentity,
    target: Coordinate,
    card_context: CardContext,
    displacement_policy: DisplacementPolicy,
    companion_policy: CompanionPolicy,
    hotkey_policy: HotkeyPolicy,
}

impl Layer for SlotMove<'_> {
    type Layer = ApplicationLayer;
}

impl<'card> From<(GridLayout, &'card [SlotIdentity], SlotIdentity, Coordinate)>
    for SlotMove<'card>
{
    fn from(
        (grid_layout, slot_identities, source_slot, target): (
            GridLayout,
            &'card [SlotIdentity],
            SlotIdentity,
            Coordinate,
        ),
    ) -> Self {
        Self {
            grid_layout,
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
        let core_slots = self.slot_identities.iter().copied();
        let core_slots: Vec<_> = core_slots
            .map(keybind_core_slot::SlotIdentity::from)
            .collect();
        let core_keys = keybind_core_custom_keys::CustomKeys::from(custom_keys);
        let slot_move = keybind_core_modification::movement::SlotMove::from((
            keybind_core_layout::GridLayout::from(self.grid_layout),
            &core_slots[..],
            keybind_core_slot::SlotIdentity::from(self.source_slot),
            keybind_core_grid::Coordinate::from(self.target),
        ));
        let slot_move = slot_move
            .set_card_context(keybind_core_slot::CardContext::from(self.card_context))
            .set_displacement_policy(
                keybind_core_modification::movement::DisplacementPolicy::from(
                    self.displacement_policy,
                ),
            )
            .set_companion_policy(keybind_core_modification::movement::CompanionPolicy::from(
                self.companion_policy,
            ))
            .set_hotkey_policy(keybind_core_modification::hotkey::HotkeyPolicy::from(
                self.hotkey_policy,
            ));
        CustomKeys::from(slot_move.change_keys(catalog.content(), core_keys))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::tests::fixture::catalog_factory;
    use crate::slot::identity::tests::fixture::ability_factory;

    const TEXT: &str = "\
[AHbz]
Hotkey=K
Buttonpos=1,1

[AHhb]
Hotkey=P
Buttonpos=0,0

";

    #[test]
    fn the_policies_decide_what_a_move_changes() {
        let catalog = catalog_factory();
        let slot_identities = ["AHhb", "AHbz"].map(ability_factory);
        let grid_layout = GridLayout::default();
        let target = "1,1".parse().unwrap();
        let slot_move = SlotMove::from((
            grid_layout,
            &slot_identities[..],
            slot_identities[0],
            target,
        ));
        let slot_moves = [
            slot_move,
            slot_move
                .set_card_context(CardContext::CommandCard)
                .set_companion_policy(CompanionPolicy::Independence)
                .set_hotkey_policy(HotkeyPolicy::Constancy),
            slot_move.set_displacement_policy(DisplacementPolicy::Obstruction),
        ];

        let texts = slot_moves.map(|slot_move| {
            let custom_keys = CustomKeys::from((&catalog, TEXT));
            slot_move.change_keys(&catalog, custom_keys).to_string()
        });

        let expectation = [
            "[AHbz]\nHotkey=Q\nButtonpos=0,0\n\n[AHhb]\nHotkey=S\nButtonpos=1,1\n\n",
            "[AHbz]\nHotkey=K\nButtonpos=0,0\n\n[AHhb]\nHotkey=P\nButtonpos=1,1\n\n",
            TEXT,
        ];
        assert_eq!(texts, expectation);
    }
}
