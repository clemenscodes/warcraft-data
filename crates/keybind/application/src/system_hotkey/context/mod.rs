use domain_driven_design_application::layer::{ApplicationLayer, Layer};
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum HotkeyContext {
    #[default]
    EveryRole,
    Player,
    Observer,
    Replay,
}

impl Layer for HotkeyContext {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_system_hotkey::HotkeyContext> for HotkeyContext {
    fn from(hotkey_context: keybind_core_system_hotkey::HotkeyContext) -> Self {
        match hotkey_context {
            keybind_core_system_hotkey::HotkeyContext::EveryRole => Self::EveryRole,
            keybind_core_system_hotkey::HotkeyContext::Player => Self::Player,
            keybind_core_system_hotkey::HotkeyContext::Observer => Self::Observer,
            keybind_core_system_hotkey::HotkeyContext::Replay => Self::Replay,
        }
    }
}

impl From<HotkeyContext> for keybind_core_system_hotkey::HotkeyContext {
    fn from(hotkey_context: HotkeyContext) -> Self {
        match hotkey_context {
            HotkeyContext::EveryRole => Self::EveryRole,
            HotkeyContext::Player => Self::Player,
            HotkeyContext::Observer => Self::Observer,
            HotkeyContext::Replay => Self::Replay,
        }
    }
}

impl HotkeyContext {
    pub fn overlaps(&self, counterpart: Self) -> bool {
        let core_context = keybind_core_system_hotkey::HotkeyContext::from(*self);
        let core_counterpart = keybind_core_system_hotkey::HotkeyContext::from(counterpart);
        core_context.overlaps(core_counterpart)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_context_of_a_hotkey_survives_the_core() {
        let hotkey_contexts = [
            HotkeyContext::EveryRole,
            HotkeyContext::Player,
            HotkeyContext::Observer,
            HotkeyContext::Replay,
        ];

        let core_hotkey_contexts = hotkey_contexts
            .map(keybind_core_system_hotkey::HotkeyContext::from);

        assert_eq!(
            core_hotkey_contexts.map(HotkeyContext::from),
            hotkey_contexts
        );
    }
}
