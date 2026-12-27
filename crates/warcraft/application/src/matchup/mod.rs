mod query;

use domain_driven_design_core::application_service::ApplicationService;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::query::SynchronousQueryHandler;
pub use query::MatchupQuery;
use warcraft_core_catalog::Catalog;
use warcraft_core_statistics::Matchup;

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
    use warcraft_core_catalog::tests::fixture::catalog_factory;
    use warcraft_core_combat::{AttackType, DefenseType};
    use warcraft_core_statistics::MatchupStrength;

    #[test]
    fn a_matchup_follows_from_the_damage_matrix_of_the_catalog() {
        let matchups = Matchups::from(catalog_factory());
        let query = MatchupQuery::from((AttackType::NormalAttack, DefenseType::MediumArmor));

        let matchup = matchups.resolve_query(query);

        assert_eq!(matchup.damage_factor(), 1.5);
        assert_eq!(matchup.strength(), MatchupStrength::Strength);
    }
}
