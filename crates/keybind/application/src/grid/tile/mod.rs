mod mark;

use crate::grid::query::GridQuery;
use crate::slot::SlotDisplay;
use crate::slot::icon::IconPath;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::read_model::ReadModel;
use keybind_core_hotkey::HotkeyToken;
use keybind_core_slot::SlotIdentity;
pub use mark::TileMark;
use std::collections::BTreeSet;
use warcraft_core_catalog::Catalog;
use warcraft_core_grid::Coordinate;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Tile {
    coordinate: Coordinate,
    slot_identity: Option<SlotIdentity>,
    slot_display: SlotDisplay,
    hotkey_token: HotkeyToken,
    marks: BTreeSet<TileMark>,
}

impl Layer for Tile {
    type Layer = ApplicationLayer;
}

impl ReadModel for Tile {}

impl From<(&GridQuery<'_>, Coordinate)> for Tile {
    fn from((grid_query, coordinate): (&GridQuery<'_>, Coordinate)) -> Self {
        let letter = grid_query.grid_layout().letter(coordinate);
        Self {
            coordinate,
            slot_identity: None,
            slot_display: SlotDisplay::default(),
            hotkey_token: HotkeyToken::from(letter),
            marks: BTreeSet::new(),
        }
    }
}

impl Tile {
    pub fn coordinate(&self) -> Coordinate {
        self.coordinate
    }

    pub fn maybe_slot(&self) -> Option<SlotIdentity> {
        self.slot_identity
    }

    pub fn name(&self) -> &str {
        self.slot_display.name()
    }

    pub fn maybe_icon(&self) -> Option<&IconPath> {
        self.slot_display.maybe_icon()
    }

    pub fn hotkey_token(&self) -> HotkeyToken {
        self.hotkey_token
    }

    pub fn has_mark(&self, tile_mark: TileMark) -> bool {
        self.marks.contains(&tile_mark)
    }

    pub fn has_command(&self) -> bool {
        matches!(self.slot_identity, Some(SlotIdentity::Command { .. }))
    }

    pub(super) fn insert_slot(
        self,
        catalog: &Catalog,
        grid_query: &GridQuery<'_>,
        conflict_tokens: &BTreeSet<HotkeyToken>,
        slot_identity: SlotIdentity,
    ) -> Self {
        let custom_keys = grid_query.custom_keys();
        let grid_behavior = grid_query.grid_behavior();
        let card_context = grid_behavior.card_context();
        let grid_layout = grid_query.grid_layout();
        let object_identity = slot_identity.object_identity();
        let tier_index = grid_query.tier_selection().tier_index(object_identity);
        let slot_display = SlotDisplay::from((catalog, custom_keys, slot_identity));
        let hotkey_token = custom_keys.maybe_token(slot_identity, card_context, grid_layout);
        let has_conflict = hotkey_token.is_some_and(|token| conflict_tokens.contains(&token));
        let has_passive_badge = grid_behavior.has_command_buttons()
            && catalog.has_passive_icon(object_identity);
        let has_selection = grid_query.is_selected_slot(slot_identity);
        let has_drag_handle = grid_query.is_draggable_slot(slot_identity);
        let marks = [
            has_selection.then_some(TileMark::Selection),
            has_conflict.then_some(TileMark::HotkeyConflict),
            has_passive_badge.then_some(TileMark::PassiveBadge),
            has_drag_handle.then_some(TileMark::DragHandle),
        ];
        Self {
            coordinate: self.coordinate,
            slot_identity: Some(slot_identity),
            slot_display: slot_display.select_tier(catalog, slot_identity, tier_index),
            hotkey_token: hotkey_token.unwrap_or(self.hotkey_token),
            marks: marks.into_iter().flatten().collect(),
        }
    }
}
