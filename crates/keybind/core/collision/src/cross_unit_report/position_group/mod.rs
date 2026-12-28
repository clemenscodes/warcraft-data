use crate::catalog_names::CatalogNames;
use crate::cross_unit_report::SlotUnits;
use crate::cross_unit_report::affected_unit::AffectedUnit;
use crate::cross_unit_report::cell_context::CellContext;
use crate::cross_unit_report::colliding_slot::CollidingSlot;
use crate::cross_unit_report::island::Island;
use crate::cross_unit_report::shared_slot::SharedSlot;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
use keybind_core_command_card::GridRole;
use keybind_core_grid::Coordinate;
use keybind_core_identity::ObjectIdentity;
use keybind_core_slot::SlotIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PositionGroup {
    coordinate: Coordinate,
    grid_role: GridRole,
    shared_slots: Vec<SharedSlot>,
    affected_units: Vec<AffectedUnit>,
}

impl Layer for PositionGroup {
    type Layer = DomainLayer;
}

impl ReadModel for PositionGroup {}

impl From<(CellContext, &SlotUnits, Island)> for PositionGroup {
    fn from((cell_context, slot_units, island): (CellContext, &SlotUnits, Island)) -> Self {
        let mut shared_slots: Vec<SharedSlot> = slot_units
            .iter()
            .filter(|(slot_identity, units)| {
                units.len() > 1 && island.slot_identities().contains(slot_identity)
            })
            .map(|(slot_identity, units)| SharedSlot::from((*slot_identity, units)))
            .collect();
        shared_slots.sort_by_key(|shared_slot| shared_slot.slot_identity().text());
        let mut affected_units = island.affected_units();
        affected_units.sort();
        Self {
            coordinate: cell_context.coordinate(),
            grid_role: cell_context.grid_role(),
            shared_slots,
            affected_units,
        }
    }
}

impl PositionGroup {
    pub(crate) fn compose_groups(
        cell_context: CellContext,
        slot_units: &SlotUnits,
        catalog_names: CatalogNames<'_>,
    ) -> Vec<Self> {
        let affected_units = Self::compose_units(slot_units, catalog_names);
        let mut position_groups: Vec<Self> = Island::compose_islands(affected_units.into_iter())
            .into_iter()
            .map(|island| Self::from((cell_context, slot_units, island)))
            .filter(|position_group| !position_group.shared_slots.is_empty())
            .collect();
        position_groups.sort_by(|group, counterpart| group.sort_key().cmp(&counterpart.sort_key()));
        position_groups
    }

    pub fn coordinate(&self) -> Coordinate {
        self.coordinate
    }

    pub fn grid_role(&self) -> GridRole {
        self.grid_role
    }

    pub fn shared_slots(&self) -> &[SharedSlot] {
        &self.shared_slots
    }

    pub fn affected_units(&self) -> &[AffectedUnit] {
        &self.affected_units
    }

    fn compose_units(slot_units: &SlotUnits, catalog_names: CatalogNames<'_>) -> Vec<AffectedUnit> {
        let shared_objects: BTreeSet<ObjectIdentity> = slot_units
            .iter()
            .filter(|(_, units)| units.len() > 1)
            .map(|(slot_identity, _)| slot_identity.object_identity())
            .collect();
        let mut unit_slots: BTreeMap<ObjectIdentity, BTreeMap<ObjectIdentity, SlotIdentity>> = BTreeMap::new();
        for (slot_identity, units) in slot_units {
            for unit_identity in units {
                let object_slots = unit_slots.entry(*unit_identity).or_default();
                let object_identity = slot_identity.object_identity();
                object_slots
                    .entry(object_identity)
                    .or_insert(*slot_identity);
            }
        }
        unit_slots
            .into_iter()
            .filter(|(_, object_slots)| {
                object_slots.len() > 1
                    && object_slots
                        .keys()
                        .any(|object_identity| shared_objects.contains(object_identity))
            })
            .filter_map(|(unit_identity, object_slots)| {
                let unit_name = catalog_names.maybe_unit_name(unit_identity)?;
                let colliding_slots = object_slots
                    .into_values()
                    .map(|slot_identity| {
                        let slot_name = catalog_names.resolve_slot_name(slot_identity);
                        let unit_count = slot_units.get(&slot_identity).map_or(1, BTreeSet::len);
                        CollidingSlot::from((slot_identity, slot_name, unit_count))
                    })
                    .collect();
                Some(AffectedUnit::from((
                    unit_identity,
                    unit_name,
                    colliding_slots,
                )))
            })
            .collect()
    }

    fn sort_key(&self) -> (Option<&'static str>, Option<&str>) {
        let slot_text = self
            .shared_slots
            .first()
            .map(|shared_slot| shared_slot.slot_identity().text());
        let unit_name = self.affected_units.first().map(AffectedUnit::unit_name);
        (slot_text, unit_name)
    }
}

impl fmt::Display for PositionGroup {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            coordinate,
            grid_role,
            ..
        } = self;
        let unit_count = self.affected_units.len();
        let unit_text: String = self
            .affected_units
            .iter()
            .map(|affected_unit| format!("{affected_unit}\n"))
            .collect();
        write!(
            formatter,
            "Position ({coordinate}) [{grid_role}] \u{2014} {unit_count} unit(s) affected:\n{unit_text}"
        )
    }
}
