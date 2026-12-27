use crate::slot::detail::SlotDetail;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::query::Query;
use keybind_core_command_card::GridRole;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_slot::SlotIdentity;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct SlotDetailQuery<'keys> {
    custom_keys: &'keys CustomKeys,
    slot_identity: SlotIdentity,
    grid_role: GridRole,
    host_unit: Option<ObjectIdentity>,
    replacement_unit: Option<ObjectIdentity>,
}

impl Layer for SlotDetailQuery<'_> {
    type Layer = ApplicationLayer;
}

impl Query for SlotDetailQuery<'_> {
    type Output = SlotDetail;
}

impl<'keys> From<(&'keys CustomKeys, SlotIdentity)> for SlotDetailQuery<'keys> {
    fn from((custom_keys, slot_identity): (&'keys CustomKeys, SlotIdentity)) -> Self {
        Self {
            custom_keys,
            slot_identity,
            grid_role: GridRole::MainCommand,
            host_unit: None,
            replacement_unit: None,
        }
    }
}

impl<'keys> SlotDetailQuery<'keys> {
    pub fn set_grid_role(self, grid_role: GridRole) -> Self {
        Self { grid_role, ..self }
    }

    pub fn set_host_unit(self, host_unit: Option<ObjectIdentity>) -> Self {
        Self { host_unit, ..self }
    }

    pub fn set_replacement_unit(self, replacement_unit: Option<ObjectIdentity>) -> Self {
        Self {
            replacement_unit,
            ..self
        }
    }

    pub(super) fn custom_keys(&self) -> &'keys CustomKeys {
        self.custom_keys
    }

    pub(super) fn slot_identity(&self) -> SlotIdentity {
        self.slot_identity
    }

    pub(super) fn grid_role(&self) -> GridRole {
        self.grid_role
    }

    pub(super) fn maybe_host_unit(&self) -> Option<ObjectIdentity> {
        self.host_unit
    }

    pub(super) fn maybe_replacement_unit(&self) -> Option<ObjectIdentity> {
        self.replacement_unit
    }
}
