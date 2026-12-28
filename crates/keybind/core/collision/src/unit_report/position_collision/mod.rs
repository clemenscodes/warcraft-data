use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_command_card::{CommandGrid, GridRole};
use keybind_core_custom_keys::CustomKeys;
use keybind_core_grid::{Column, Coordinate, Row};
use keybind_core_slot::{CardContext, SlotIdentity};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PositionCollision {
    grid_role: GridRole,
    coordinate: Coordinate,
    slot_identities: Vec<SlotIdentity>,
}

impl Layer for PositionCollision {
    type Layer = DomainLayer;
}

impl ValueObject for PositionCollision {}

impl PositionCollision {
    pub(crate) fn compose_collisions(
        command_grid: &CommandGrid,
        custom_keys: &CustomKeys,
    ) -> Vec<Self> {
        let grid_role = command_grid.grid_role();
        let card_context = CardContext::from(grid_role);
        let mut cells: BTreeMap<(Row, Column), Vec<SlotIdentity>> = BTreeMap::new();
        for slot_identity in command_grid.slot_identities() {
            if let Some(coordinate) = custom_keys.maybe_position(slot_identity, card_context) {
                let cell = (coordinate.row(), coordinate.column());
                cells.entry(cell).or_default().push(slot_identity);
            }
        }
        cells
            .into_iter()
            .filter(|(_, slot_identities)| slot_identities.len() > 1)
            .map(|((row, column), slot_identities)| Self {
                grid_role,
                coordinate: Coordinate::from((column, row)),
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

    pub fn slot_identities(&self) -> &[SlotIdentity] {
        &self.slot_identities
    }
}

impl fmt::Display for PositionCollision {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let slot_texts: Vec<&str> = self
            .slot_identities
            .iter()
            .map(SlotIdentity::text)
            .collect();
        let slot_text = slot_texts.join(", ");
        let Self {
            grid_role,
            coordinate,
            ..
        } = self;
        write!(
            formatter,
            "  position ({coordinate}) {grid_role:?}  {slot_text}"
        )
    }
}
