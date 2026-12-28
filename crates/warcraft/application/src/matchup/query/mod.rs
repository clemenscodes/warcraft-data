use crate::combat::{AttackType, DefenseType};
use crate::matchup::Matchup;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct MatchupQuery {
    attack_type: AttackType,
    defense_type: DefenseType,
}

impl Layer for MatchupQuery {
    type Layer = ApplicationLayer;
}

impl Query for MatchupQuery {
    type Output = Matchup;
}

impl From<(AttackType, DefenseType)> for MatchupQuery {
    fn from((attack_type, defense_type): (AttackType, DefenseType)) -> Self {
        Self {
            attack_type,
            defense_type,
        }
    }
}

impl MatchupQuery {
    pub(crate) fn attack_type(&self) -> AttackType {
        self.attack_type
    }

    pub(crate) fn defense_type(&self) -> DefenseType {
        self.defense_type
    }
}
