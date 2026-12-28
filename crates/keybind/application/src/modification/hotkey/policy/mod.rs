use domain_driven_design_application::layer::{ApplicationLayer, Layer};
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum HotkeyPolicy {
    #[default]
    GridLetter,
    Constancy,
}

impl Layer for HotkeyPolicy {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_modification::hotkey::HotkeyPolicy> for HotkeyPolicy {
    fn from(hotkey_policy: keybind_core_modification::hotkey::HotkeyPolicy) -> Self {
        match hotkey_policy {
            keybind_core_modification::hotkey::HotkeyPolicy::GridLetter => Self::GridLetter,
            keybind_core_modification::hotkey::HotkeyPolicy::Constancy => Self::Constancy,
        }
    }
}

impl From<HotkeyPolicy> for keybind_core_modification::hotkey::HotkeyPolicy {
    fn from(hotkey_policy: HotkeyPolicy) -> Self {
        match hotkey_policy {
            HotkeyPolicy::GridLetter => Self::GridLetter,
            HotkeyPolicy::Constancy => Self::Constancy,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_policy_of_a_hotkey_survives_the_core() {
        let hotkey_policies = [HotkeyPolicy::GridLetter, HotkeyPolicy::Constancy];

        let core_hotkey_policies = hotkey_policies
            .map(keybind_core_modification::hotkey::HotkeyPolicy::from);

        assert_eq!(
            core_hotkey_policies.map(HotkeyPolicy::from),
            hotkey_policies
        );
    }
}
