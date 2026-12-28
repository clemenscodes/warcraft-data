use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_command_card::{CommandGrid, GridRole};
use keybind_core_custom_keys::CustomKeys;
use keybind_core_grid::{Column, Coordinate, Row};
use keybind_core_hotkey::HotkeyToken;
use keybind_core_key::letter::Letter;
use keybind_core_layout::GridLayout;
use keybind_core_slot::{CardContext, SlotIdentity};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct HotkeyCollision {
    grid_role: GridRole,
    coordinate: Coordinate,
    letter: Letter,
    slot_identities: Vec<SlotIdentity>,
}

impl Layer for HotkeyCollision {
    type Layer = DomainLayer;
}

impl ValueObject for HotkeyCollision {}

impl HotkeyCollision {
    pub(crate) fn compose_collisions(
        command_grid: &CommandGrid,
        custom_keys: &CustomKeys,
        grid_layout: &GridLayout,
    ) -> Vec<Self> {
        let grid_role = command_grid.grid_role();
        let card_context = CardContext::from(grid_role);
        let mut cells: BTreeMap<(Row, Column, Letter), Vec<SlotIdentity>> = BTreeMap::new();
        for slot_identity in command_grid.slot_identities() {
            let token = custom_keys.maybe_token(slot_identity, card_context, grid_layout);
            let letter = token.as_ref().and_then(HotkeyToken::maybe_letter);
            let coordinate = letter.and_then(|letter| grid_layout.maybe_coordinate(letter));
            if let Some((letter, coordinate)) = letter.zip(coordinate) {
                let cell = (coordinate.row(), coordinate.column(), letter);
                let slot_identities = cells.entry(cell).or_default();
                let object_identity = slot_identity.object_identity();
                if slot_identities
                    .iter()
                    .all(|occupant| occupant.object_identity() != object_identity)
                {
                    slot_identities.push(slot_identity);
                }
            }
        }
        cells
            .into_iter()
            .filter(|(_, slot_identities)| slot_identities.len() > 1)
            .map(|((row, column, letter), slot_identities)| Self {
                grid_role,
                coordinate: Coordinate::from((column, row)),
                letter,
                slot_identities,
            })
            .collect()
    }

    pub fn grid_role(&self) -> GridRole {
        self.grid_role
    }

    pub fn coordinate(&self) -> Coordinate {
        self.coordinate
    }

    pub fn letter(&self) -> Letter {
        self.letter
    }

    pub fn slot_identities(&self) -> &[SlotIdentity] {
        &self.slot_identities
    }
}

impl fmt::Display for HotkeyCollision {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let slot_texts: Vec<&str> = self
            .slot_identities
            .iter()
            .map(SlotIdentity::text)
            .collect();
        let slot_text = slot_texts.join(", ");
        let Self {
            grid_role, letter, ..
        } = self;
        write!(formatter, "  hotkey {letter} {grid_role:?}  {slot_text}")
    }
}
