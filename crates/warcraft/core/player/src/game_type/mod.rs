pub mod campaign;
pub mod custom_game;
pub mod melee;

use campaign::CampaignType;
use custom_game::CustomGameType;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use melee::MeleeType;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum GameType {
    Melee { melee_type: MeleeType },
    CustomGame { custom_game_type: CustomGameType },
    Campaign { campaign_type: CampaignType },
}

impl Layer for GameType {
    type Layer = DomainLayer;
}

impl ValueObject for GameType {}

impl From<MeleeType> for GameType {
    fn from(melee_type: MeleeType) -> Self {
        Self::Melee { melee_type }
    }
}

impl From<CustomGameType> for GameType {
    fn from(custom_game_type: CustomGameType) -> Self {
        Self::CustomGame { custom_game_type }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_type_of_a_family_is_a_type_of_a_game() {
        let melee_type = MeleeType::FreeForAll;
        let custom_game_type = CustomGameType::Legion;

        let melee = GameType::from(melee_type);
        let custom_game = GameType::from(custom_game_type);

        assert_eq!(melee, GameType::Melee { melee_type });
        assert_eq!(custom_game, GameType::CustomGame { custom_game_type });
    }
}
