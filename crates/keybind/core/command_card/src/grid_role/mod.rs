use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use keybind_core_slot::CardContext;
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
    type Layer = DomainLayer;
}

impl ValueObject for GridRole {}

impl From<GridRole> for CardContext {
    fn from(grid_role: GridRole) -> Self {
        if grid_role.is_research() {
            Self::ResearchMenu
        } else {
            Self::CommandCard
        }
    }
}

impl GridRole {
    pub fn is_research(&self) -> bool {
        match self {
            Self::HeroSkillTree => true,
            Self::MainCommand | Self::BuildMenu | Self::UprootedForm => false,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::MainCommand => "main command",
            Self::BuildMenu => "build menu",
            Self::UprootedForm => "uprooted",
            Self::HeroSkillTree => "research",
        }
    }
}

impl fmt::Display for GridRole {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.label().fmt(formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GRID_ROLES: [GridRole; 4] = [
        GridRole::MainCommand,
        GridRole::BuildMenu,
        GridRole::UprootedForm,
        GridRole::HeroSkillTree,
    ];

    #[test]
    fn only_the_skill_tree_is_a_grid_of_research() {
        let grid_roles = GRID_ROLES;

        let research_roles = grid_roles.map(|grid_role| grid_role.is_research());

        assert_eq!(research_roles, [false, false, false, true]);
        let card_contexts = grid_roles.map(CardContext::from);
        let mut expectation = [CardContext::CommandCard; 4];
        expectation[3] = CardContext::ResearchMenu;
        assert_eq!(card_contexts, expectation);
    }

    #[test]
    fn the_roles_are_in_the_order_of_a_report() {
        let mut grid_roles = [
            GridRole::HeroSkillTree,
            GridRole::UprootedForm,
            GridRole::MainCommand,
            GridRole::BuildMenu,
        ];

        grid_roles.sort();

        assert_eq!(grid_roles, GRID_ROLES);
    }

    #[test]
    fn a_role_reads_as_its_label() {
        let grid_roles = GRID_ROLES;

        let texts = grid_roles.map(|grid_role| grid_role.to_string());

        let expectation = ["main command", "build menu", "uprooted", "research"];
        assert_eq!(texts, expectation);
        let main_role = GridRole::MainCommand;
        assert_eq!(format!("{main_role:14}|"), "main command  |");
    }
}
