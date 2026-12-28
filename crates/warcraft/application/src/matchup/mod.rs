mod query;
mod strength;

use crate::balance::DamageMatrix;
use crate::catalog::Catalog;
use crate::combat::{AttackType, DefenseType};
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::SynchronousQueryHandler;
use domain_driven_design_application::read_model::ReadModel;
pub use query::MatchupQuery;
pub use strength::MatchupStrength;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Matchups {
    catalog: Catalog,
}

impl Layer for Matchups {
    type Layer = ApplicationLayer;
}

impl ApplicationService for Matchups {}

impl From<Catalog> for Matchups {
    fn from(catalog: Catalog) -> Self {
        Self { catalog }
    }
}

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct Matchup {
    matchup: warcraft_core_statistics::Matchup,
}

impl Layer for Matchup {
    type Layer = ApplicationLayer;
}

impl ReadModel for Matchup {}

impl From<(AttackType, DefenseType, DamageMatrix)> for Matchup {
    fn from(
        (attack_type, defense_type, damage_matrix): (AttackType, DefenseType, DamageMatrix),
    ) -> Self {
        let matchup = warcraft_core_statistics::Matchup::from((
            warcraft_core_combat::AttackType::from(attack_type),
            warcraft_core_combat::DefenseType::from(defense_type),
            warcraft_core_balance::DamageMatrix::from(damage_matrix),
        ));
        Self { matchup }
    }
}

impl Matchup {
    pub fn damage_factor(&self) -> f32 {
        self.matchup.damage_factor()
    }

    pub fn strength(&self) -> MatchupStrength {
        MatchupStrength::from(self.matchup.strength())
    }
}

impl SynchronousQueryHandler<MatchupQuery> for Matchups {
    fn resolve_query(&self, query: MatchupQuery) -> Matchup {
        let attack_type = query.attack_type();
        let defense_type = query.defense_type();
        let damage_matrix = self.catalog.gameplay_constants().damage_matrix();
        Matchup::from((attack_type, defense_type, damage_matrix))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::tests::fixture::catalog_factory;

    #[test]
    fn a_matchup_follows_from_the_damage_matrix_of_the_catalog() {
        let matchups = Matchups::from(catalog_factory());
        let query = MatchupQuery::from((AttackType::NormalAttack, DefenseType::MediumArmor));

        let matchup = matchups.resolve_query(query);

        assert_eq!(matchup.damage_factor(), 1.5);
        assert_eq!(matchup.strength(), MatchupStrength::Strength);
    }
}
