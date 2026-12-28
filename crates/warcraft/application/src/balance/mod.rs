mod matrix;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
pub use matrix::DamageMatrix;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct GameplayConstants {
    constants: warcraft_core_balance::GameplayConstants,
}

impl Layer for GameplayConstants {
    type Layer = ApplicationLayer;
}

impl ReadModel for GameplayConstants {}

impl GameplayConstants {
    pub fn maximum_hero_level(&self) -> u32 {
        self.constants.maximum_hero_level()
    }

    pub fn damage_matrix(&self) -> DamageMatrix {
        DamageMatrix::from(self.constants.damage_matrix())
    }
}

impl From<warcraft_core_balance::GameplayConstants> for GameplayConstants {
    fn from(constants: warcraft_core_balance::GameplayConstants) -> Self {
        Self { constants }
    }
}

impl From<GameplayConstants> for warcraft_core_balance::GameplayConstants {
    fn from(gameplay_constants: GameplayConstants) -> Self {
        gameplay_constants.constants
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constants_have_the_level_and_the_matrix_of_the_core() {
        let core_constants = warcraft_core_balance::GameplayConstants::default();

        let constants = GameplayConstants::from(core_constants);

        let damage_matrix = DamageMatrix::from(core_constants.damage_matrix());
        let level = core_constants.maximum_hero_level();
        assert_eq!(constants.maximum_hero_level(), level);
        assert_eq!(constants.damage_matrix(), damage_matrix);
    }
}
