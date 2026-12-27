use crate::color::PlayerColor;
use crate::name::PlayerName;
use crate::race::preference::RacePreference;
use crate::slot::SlotState;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize)]
pub struct TeamPlayer {
    name: PlayerName,
    race_preference: RacePreference,
    #[serde(rename = "state")]
    slot_state: SlotState,
    color: PlayerColor,
}

impl Layer for TeamPlayer {
    type Layer = DomainLayer;
}

impl ValueObject for TeamPlayer {}

impl TeamPlayer {
    pub fn name(&self) -> &PlayerName {
        &self.name
    }

    pub fn race_preference(&self) -> RacePreference {
        self.race_preference
    }

    pub fn slot_state(&self) -> SlotState {
        self.slot_state
    }

    pub fn color(&self) -> PlayerColor {
        self.color
    }
}

impl From<(PlayerName, RacePreference, SlotState, PlayerColor)> for TeamPlayer {
    fn from(
        (name, race_preference, slot_state, color): (
            PlayerName,
            RacePreference,
            SlotState,
            PlayerColor,
        ),
    ) -> Self {
        Self {
            name,
            race_preference,
            slot_state,
            color,
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) mod fixture {
        use super::*;

        pub(crate) fn team_player_factory() -> TeamPlayer {
            let name = PlayerName::from(String::from("Alice"));
            TeamPlayer::from((
                name,
                RacePreference::Human,
                SlotState::Participation,
                PlayerColor::Teal,
            ))
        }
    }

    #[test]
    fn a_player_of_a_team_yields_what_it_is_made_from() {
        let name = PlayerName::from(String::from("Alice"));

        let team_player = fixture::team_player_factory();

        assert_eq!(team_player.name(), &name);
        assert_eq!(team_player.race_preference(), RacePreference::Human);
        assert_eq!(team_player.slot_state(), SlotState::Participation);
        assert_eq!(team_player.color(), PlayerColor::Teal);
    }
}
