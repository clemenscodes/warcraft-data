use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::read_model::ReadModel;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_hotkey::{AbilityIdentity, ButtonRole, HotkeyToken};
use warcraft_core_catalog::Catalog;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReplacementDetail {
    unit: ObjectIdentity,
    name: Option<String>,
    hotkey_token: Option<HotkeyToken>,
}

impl Layer for ReplacementDetail {
    type Layer = ApplicationLayer;
}

impl ReadModel for ReplacementDetail {}

impl From<(&Catalog, &CustomKeys, ObjectIdentity)> for ReplacementDetail {
    fn from((catalog, custom_keys, unit): (&Catalog, &CustomKeys, ObjectIdentity)) -> Self {
        let object = catalog.maybe_object(unit);
        let name = object.and_then(|object| object.names().first().cloned());
        let hotkey_token = custom_keys
            .maybe_ability_binding(AbilityIdentity::from(unit))
            .map(|ability_binding| ability_binding.select_button(ButtonRole::OnButton))
            .and_then(|button| button.maybe_hotkey())
            .and_then(|hotkey| hotkey.maybe_first_token());
        Self {
            unit,
            name,
            hotkey_token,
        }
    }
}

impl ReplacementDetail {
    pub fn unit(&self) -> ObjectIdentity {
        self.unit
    }

    pub fn maybe_name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn maybe_hotkey_token(&self) -> Option<HotkeyToken> {
        self.hotkey_token
    }
}
