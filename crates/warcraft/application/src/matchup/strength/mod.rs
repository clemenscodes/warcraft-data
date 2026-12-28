use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum MatchupStrength {
    Strength,
    #[default]
    Balance,
    Weakness,
}

impl Layer for MatchupStrength {
    type Layer = ApplicationLayer;
}

impl From<MatchupStrength> for warcraft_core_statistics::MatchupStrength {
    fn from(matchup_strength: MatchupStrength) -> Self {
        match matchup_strength {
            MatchupStrength::Strength => Self::Strength,
            MatchupStrength::Balance => Self::Balance,
            MatchupStrength::Weakness => Self::Weakness,
        }
    }
}

impl From<warcraft_core_statistics::MatchupStrength> for MatchupStrength {
    fn from(matchup_strength: warcraft_core_statistics::MatchupStrength) -> Self {
        match matchup_strength {
            warcraft_core_statistics::MatchupStrength::Strength => Self::Strength,
            warcraft_core_statistics::MatchupStrength::Balance => Self::Balance,
            warcraft_core_statistics::MatchupStrength::Weakness => Self::Weakness,
        }
    }
}

impl MatchupStrength {
    pub fn inversion(&self) -> Self {
        let strength = warcraft_core_statistics::MatchupStrength::from(*self);
        Self::from(strength.inversion())
    }
}

impl From<f32> for MatchupStrength {
    fn from(damage_factor: f32) -> Self {
        let strength = warcraft_core_statistics::MatchupStrength::from(damage_factor);
        Self::from(strength)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_matchup_strength_is_translated_into_its_counterpart_of_the_core() {
        let matchup_strengths = [
            MatchupStrength::Strength,
            MatchupStrength::Balance,
            MatchupStrength::Weakness,
        ];

        let counterparts = matchup_strengths.map(warcraft_core_statistics::MatchupStrength::from);

        let expectation = [
            warcraft_core_statistics::MatchupStrength::Strength,
            warcraft_core_statistics::MatchupStrength::Balance,
            warcraft_core_statistics::MatchupStrength::Weakness,
        ];
        assert_eq!(counterparts, expectation);
        assert_eq!(counterparts.map(MatchupStrength::from), matchup_strengths);
    }

    #[test]
    fn a_strength_follows_from_the_factor_of_the_damage_and_inverts() {
        let damage_factors = [1.5, 1.0, 0.5];

        let strengths = damage_factors.map(MatchupStrength::from);

        let expectation = [
            MatchupStrength::Strength,
            MatchupStrength::Balance,
            MatchupStrength::Weakness,
        ];
        let inversions = strengths.map(|strength| strength.inversion());
        assert_eq!(strengths, expectation);
        assert_eq!(inversions, [strengths[2], strengths[1], strengths[0]]);
    }
}
