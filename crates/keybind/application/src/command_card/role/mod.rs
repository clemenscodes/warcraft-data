use crate::slot::CardContext;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum GridRole {
    #[default]
    MainCommand,
    BuildMenu,
    UprootedForm,
    HeroSkillTree,
}

impl Layer for GridRole {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_command_card::GridRole> for GridRole {
    fn from(grid_role: keybind_core_command_card::GridRole) -> Self {
        match grid_role {
            keybind_core_command_card::GridRole::MainCommand => Self::MainCommand,
            keybind_core_command_card::GridRole::BuildMenu => Self::BuildMenu,
            keybind_core_command_card::GridRole::UprootedForm => Self::UprootedForm,
            keybind_core_command_card::GridRole::HeroSkillTree => Self::HeroSkillTree,
        }
    }
}

impl From<GridRole> for keybind_core_command_card::GridRole {
    fn from(grid_role: GridRole) -> Self {
        match grid_role {
            GridRole::MainCommand => Self::MainCommand,
            GridRole::BuildMenu => Self::BuildMenu,
            GridRole::UprootedForm => Self::UprootedForm,
            GridRole::HeroSkillTree => Self::HeroSkillTree,
        }
    }
}

impl From<GridRole> for CardContext {
    fn from(grid_role: GridRole) -> Self {
        let core_role = keybind_core_command_card::GridRole::from(grid_role);
        Self::from(keybind_core_slot::CardContext::from(core_role))
    }
}

impl GridRole {
    pub fn is_research(&self) -> bool {
        keybind_core_command_card::GridRole::from(*self).is_research()
    }

    pub fn label(&self) -> &'static str {
        keybind_core_command_card::GridRole::from(*self).label()
    }
}

impl fmt::Display for GridRole {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let core_role = keybind_core_command_card::GridRole::from(*self);
        fmt::Display::fmt(&core_role, formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_role_of_a_grid_survives_the_core() {
        let grid_roles = [
            GridRole::MainCommand,
            GridRole::BuildMenu,
            GridRole::UprootedForm,
            GridRole::HeroSkillTree,
        ];

        let core_grid_roles = grid_roles.map(keybind_core_command_card::GridRole::from);

        assert_eq!(core_grid_roles.map(GridRole::from), grid_roles);
    }

    #[test]
    fn a_skill_tree_is_the_only_grid_with_the_context_of_the_researches() {
        let grid_roles = [
            GridRole::MainCommand,
            GridRole::BuildMenu,
            GridRole::UprootedForm,
            GridRole::HeroSkillTree,
        ];

        let card_contexts = grid_roles.map(CardContext::from);

        let labels = grid_roles.map(|grid_role| grid_role.label());
        let texts = grid_roles.map(|grid_role| grid_role.to_string());
        let core_roles = grid_roles.map(keybind_core_command_card::GridRole::from);
        assert_eq!(card_contexts[..3], [CardContext::CommandCard; 3]);
        assert_eq!(card_contexts[3], CardContext::ResearchMenu);
        assert_eq!(labels, core_roles.map(|core_role| core_role.label()));
        assert_eq!(texts, core_roles.map(|core_role| core_role.to_string()));
    }

    #[test]
    fn a_role_fills_the_width_of_a_column() {
        let grid_role = GridRole::MainCommand;

        let text = format!("{grid_role:14}|");

        assert_eq!(text, "main command  |");
    }
}
