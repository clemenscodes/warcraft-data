use crate::binding_overview::slot_binding::SlotBinding;
use crate::grid_role::GridRole;
use crate::unit_grids::UnitGrids;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_hotkey::AbilityIdentity;
use keybind_core_identity::ObjectIdentity;
use keybind_core_slot::CommandCard;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BindingGroup {
    unit_identity: ObjectIdentity,
    unit_name: String,
    slot_bindings: Vec<SlotBinding>,
}

impl Layer for BindingGroup {
    type Layer = DomainLayer;
}

impl ReadModel for BindingGroup {}

impl From<(&UnitGrids, &str, &CustomKeys)> for BindingGroup {
    fn from((unit_grids, unit_name, custom_keys): (&UnitGrids, &str, &CustomKeys)) -> Self {
        let slot_bindings = unit_grids
            .maybe_command_card(GridRole::MainCommand)
            .into_iter()
            .flat_map(CommandCard::slot_identities)
            .filter_map(|slot_identity| {
                let ability_identity = AbilityIdentity::from(slot_identity.object_identity());
                let ability_binding = custom_keys.maybe_ability_binding(ability_identity)?;
                Some(SlotBinding::from((slot_identity, ability_binding)))
            })
            .collect();
        Self {
            unit_identity: unit_grids.unit_identity(),
            unit_name: String::from(unit_name),
            slot_bindings,
        }
    }
}

impl BindingGroup {
    pub fn unit_identity(&self) -> ObjectIdentity {
        self.unit_identity
    }

    pub fn unit_name(&self) -> &str {
        &self.unit_name
    }

    pub fn slot_bindings(&self) -> &[SlotBinding] {
        &self.slot_bindings
    }
}

impl fmt::Display for BindingGroup {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let unit_text = self.unit_identity.text();
        let slot_text: String = self
            .slot_bindings
            .iter()
            .map(|slot_binding| format!("{slot_binding}\n"))
            .collect();
        write!(formatter, "{} ({unit_text}):\n{slot_text}", self.unit_name)
    }
}
