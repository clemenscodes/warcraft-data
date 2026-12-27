pub mod player;
pub mod roster;

use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use player::TeamPlayer;
use serde::Serialize;
use std::collections::BTreeMap;
use std::collections::btree_map;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize)]
#[serde(transparent)]
pub struct Team {
    players: BTreeMap<u32, TeamPlayer>,
}

impl Layer for Team {
    type Layer = DomainLayer;
}

impl ValueObject for Team {}

impl Team {
    pub fn maybe_player(&self, player_index: u32) -> Option<&TeamPlayer> {
        self.players.get(&player_index)
    }
}

impl FromIterator<(u32, TeamPlayer)> for Team {
    fn from_iter<Players: IntoIterator<Item = (u32, TeamPlayer)>>(team_players: Players) -> Self {
        let players = BTreeMap::from_iter(team_players);
        Self { players }
    }
}

impl<'player> IntoIterator for &'player Team {
    type Item = (&'player u32, &'player TeamPlayer);
    type IntoIter = btree_map::Iter<'player, u32, TeamPlayer>;

    fn into_iter(self) -> Self::IntoIter {
        self.players.iter()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use player::tests::fixture::team_player_factory;

    #[test]
    fn a_team_contains_its_players_in_the_order_of_their_indices() {
        let team_player = team_player_factory();
        let team_players = [(2, team_player.clone()), (1, team_player.clone())];

        let team = Team::from_iter(team_players);

        let player_indexes = team.into_iter().map(|(player_index, _)| *player_index);
        assert_eq!(Vec::from_iter(player_indexes), [1, 2]);
        assert_eq!(team.maybe_player(1), Some(&team_player));
        assert_eq!(team.maybe_player(3), None);
    }
}
