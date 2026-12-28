use domain_driven_design_application::layer::{ApplicationLayer, Layer};
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum ButtonRole {
    #[default]
    OnButton,
    OffButton,
    ResearchButton,
}

impl Layer for ButtonRole {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_hotkey::ButtonRole> for ButtonRole {
    fn from(button_role: keybind_core_hotkey::ButtonRole) -> Self {
        match button_role {
            keybind_core_hotkey::ButtonRole::OnButton => Self::OnButton,
            keybind_core_hotkey::ButtonRole::OffButton => Self::OffButton,
            keybind_core_hotkey::ButtonRole::ResearchButton => Self::ResearchButton,
        }
    }
}

impl From<ButtonRole> for keybind_core_hotkey::ButtonRole {
    fn from(button_role: ButtonRole) -> Self {
        match button_role {
            ButtonRole::OnButton => Self::OnButton,
            ButtonRole::OffButton => Self::OffButton,
            ButtonRole::ResearchButton => Self::ResearchButton,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_role_of_a_button_survives_the_core() {
        let button_roles = [
            ButtonRole::OnButton,
            ButtonRole::OffButton,
            ButtonRole::ResearchButton,
        ];

        let core_button_roles = button_roles.map(keybind_core_hotkey::ButtonRole::from);

        assert_eq!(core_button_roles.map(ButtonRole::from), button_roles);
    }
}
