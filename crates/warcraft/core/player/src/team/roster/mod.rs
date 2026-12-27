use crate::team::Team;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use serde::Serialize;
use std::collections::BTreeMap;
use std::collections::btree_map;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize)]
#[serde(transparent)]
pub struct TeamRoster {
    teams: BTreeMap<u8, Team>,
}

impl Layer for TeamRoster {
    type Layer = DomainLayer;
}

impl ValueObject for TeamRoster {}

impl TeamRoster {
    pub fn maybe_team(&self, team_index: u8) -> Option<&Team> {
        self.teams.get(&team_index)
    }
}

impl FromIterator<(u8, Team)> for TeamRoster {
    fn from_iter<Teams: IntoIterator<Item = (u8, Team)>>(roster_teams: Teams) -> Self {
        let teams = BTreeMap::from_iter(roster_teams);
        Self { teams }
    }
}

impl<'team> IntoIterator for &'team TeamRoster {
    type Item = (&'team u8, &'team Team);
    type IntoIter = btree_map::Iter<'team, u8, Team>;

    fn into_iter(self) -> Self::IntoIter {
        self.teams.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::team::player::tests::fixture::team_player_factory;

    #[test]
    fn a_roster_contains_its_teams_in_the_order_of_their_indices() {
        let team = Team::from_iter([(0, team_player_factory())]);
        let teams = [(1, Team::default()), (0, team.clone())];

        let team_roster = TeamRoster::from_iter(teams);

        let team_indexes = team_roster.into_iter().map(|(team_index, _)| *team_index);
        assert_eq!(Vec::from_iter(team_indexes), [0, 1]);
        assert_eq!(team_roster.maybe_team(0), Some(&team));
        assert_eq!(team_roster.maybe_team(2), None);
    }

    #[test]
    fn a_roster_serializes_as_the_players_by_team_and_index() {
        let team = Team::from_iter([(0, team_player_factory())]);
        let team_roster = TeamRoster::from_iter([(1, team)]);

        let json = serde_json::to_string(&team_roster).unwrap();

        let expectation = concat!(
            r#"{"1":{"0":{"name":"Alice","race_preference":"Human","#,
            r#""state":"Playing","color":"Teal"}}}"#
        );
        assert_eq!(json, expectation);
    }
}
