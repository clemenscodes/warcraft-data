use crate::hotkey::HotkeyToken;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct OffStateDetail {
    name: Option<String>,
    ubertip: Option<String>,
    hotkey_token: Option<HotkeyToken>,
}

impl Layer for OffStateDetail {
    type Layer = ApplicationLayer;
}

impl ReadModel for OffStateDetail {}

impl From<(Option<String>, Option<String>, Option<HotkeyToken>)> for OffStateDetail {
    fn from(
        (name, ubertip, hotkey_token): (Option<String>, Option<String>, Option<HotkeyToken>),
    ) -> Self {
        Self {
            name,
            ubertip,
            hotkey_token,
        }
    }
}

impl OffStateDetail {
    pub fn maybe_name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn maybe_ubertip(&self) -> Option<&str> {
        self.ubertip.as_deref()
    }

    pub fn maybe_hotkey_token(&self) -> Option<HotkeyToken> {
        self.hotkey_token
    }
}
