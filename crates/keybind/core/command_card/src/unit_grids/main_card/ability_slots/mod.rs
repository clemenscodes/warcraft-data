use crate::unit_grids::card_draft::CardSlot;
use crate::unit_grids::slot_source::SlotSource;
use alloc::vec;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_ability::AbilityClass;
use keybind_core_catalog::{DEVOUR_ABILITY, UnitAbility};
use keybind_core_grid::Coordinate;
use keybind_core_hotkey::AbilityIdentity;
use keybind_core_identity::ObjectIdentity;
use keybind_core_object::Object;
use keybind_core_slot::SlotIdentity;
use keybind_core_unit::UnitKind;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct AbilitySlots {
    card_slots: Vec<CardSlot>,
}

impl Layer for AbilitySlots {
    type Layer = DomainLayer;
}

impl ValueObject for AbilitySlots {}

impl From<SlotSource<'_>> for AbilitySlots {
    fn from(slot_source: SlotSource<'_>) -> Self {
        let definition = slot_source.definition();
        let hero_abilities = definition.hero_abilities().iter();
        let abilities = definition.abilities().iter().chain(hero_abilities);
        let button_positions: Vec<Coordinate> = abilities
            .clone()
            .filter_map(|ability| slot_source.catalog().maybe_object(*ability))
            .filter_map(Object::maybe_default_button_position)
            .collect();
        let card_slots = abilities
            .filter(|ability| Self::has_button(slot_source, **ability))
            .flat_map(|ability| Self::compose_slots(slot_source, *ability, &button_positions))
            .collect();
        Self { card_slots }
    }
}

impl IntoIterator for AbilitySlots {
    type Item = CardSlot;
    type IntoIter = alloc::vec::IntoIter<CardSlot>;

    fn into_iter(self) -> Self::IntoIter {
        self.card_slots.into_iter()
    }
}

impl AbilitySlots {
    fn has_button(slot_source: SlotSource<'_>, ability: ObjectIdentity) -> bool {
        let catalog = slot_source.catalog();
        let unit_identity = slot_source.unit_identity();
        let has_single_level = slot_source.definition().hero_abilities().contains(&ability)
            && catalog.maybe_ability(ability).is_some_and(|definition| {
                definition.maximum_level() <= 1 && definition.class() == AbilityClass::Standard
            });
        let has_uprooted_button = ability == DEVOUR_ABILITY
            && catalog.has_root_ability(unit_identity);
        let has_surface_button = catalog.is_burrowed_unit(unit_identity)
            && !catalog.has_alternate_state(ability);
        let has_concealment = UnitAbility::from((unit_identity, ability)).has_concealment();
        let has_host_morph = catalog.is_host_morph(ability, unit_identity);
        !(has_single_level
            || has_uprooted_button
            || has_surface_button
            || has_concealment
            || has_host_morph)
    }

    fn compose_slots(
        slot_source: SlotSource<'_>,
        ability: ObjectIdentity,
        button_positions: &[Coordinate],
    ) -> Vec<CardSlot> {
        let Some(button_slot) = slot_source.maybe_ability_slot(ability) else {
            return Vec::new();
        };
        let catalog = slot_source.catalog();
        let unit_identity = slot_source.unit_identity();
        let ability_identity = AbilityIdentity::from(ability);
        let off_state = SlotIdentity::OffState { ability_identity };
        let button_position = button_slot.maybe_coordinate();
        let has_unit_morph = catalog.maybe_morph_unit(ability) == Some(unit_identity);
        let has_alternate_start = catalog.has_alternate_start(unit_identity)
            && catalog.has_alternate_state(ability);
        if has_unit_morph || has_alternate_start {
            return vec![CardSlot::from((off_state, button_position))];
        }
        let off_position = button_position
            .and_then(|_| Self::maybe_off_position(slot_source, ability))
            .filter(|coordinate| !button_positions.contains(coordinate));
        let off_slot = off_position.map(|coordinate| CardSlot::from((off_state, Some(coordinate))));
        Vec::from_iter([button_slot].into_iter().chain(off_slot))
    }

    fn maybe_off_position(
        slot_source: SlotSource<'_>,
        ability: ObjectIdentity,
    ) -> Option<Coordinate> {
        match slot_source.definition().kind() {
            UnitKind::Structure => {
                let definition = slot_source.catalog().maybe_ability(ability);
                definition.and_then(|definition| definition.off_state().maybe_button_position())
            }
            UnitKind::Hero | UnitKind::Soldier | UnitKind::Worker => None,
        }
    }
}
