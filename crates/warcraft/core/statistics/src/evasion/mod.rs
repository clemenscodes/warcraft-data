use domain_driven_design_application::layer::{DomainLayer, Layer};

const EVASION_CEILING: f32 = 0.95;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct Evasion {
    chance: f32,
}

impl Layer for Evasion {
    type Layer = DomainLayer;
}

impl Evasion {
    pub fn chance(&self) -> f32 {
        self.chance
    }

    pub fn percent(&self) -> f32 {
        self.chance * 100.0
    }

    pub fn is_zero(&self) -> bool {
        self.chance <= 0.0
    }

    pub fn resolve_survival_factor(&self) -> f32 {
        let evasion_chance = self.chance.clamp(0.0, EVASION_CEILING);
        1.0 / (1.0 - evasion_chance)
    }
}

impl From<f32> for Evasion {
    fn from(chance: f32) -> Self {
        Self { chance }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_evasion_yields_its_chance() {
        let chance = 0.25;

        let evasion = Evasion::from(chance);

        assert_eq!(evasion.chance(), 0.25);
    }

    #[test]
    fn a_quarter_of_a_chance_is_twenty_five_percent() {
        let evasion = Evasion::from(0.25);

        let percent = evasion.percent();

        assert_eq!(percent, 25.0);
    }

    #[test]
    fn an_evasion_is_zero_only_without_a_positive_chance() {
        let evasions = [0.2, 0.0, -0.1].map(Evasion::from);

        let zeros = evasions.map(|evasion| evasion.is_zero());

        assert_eq!(zeros, [false, true, true]);
    }

    #[test]
    fn a_certain_evasion_strengthens_a_unit_no_more_than_the_ceiling() {
        let evasions = [1.0, 0.95].map(Evasion::from);

        let [evasion_factor, expectation] = evasions
            .map(|evasion| evasion.resolve_survival_factor());

        assert_eq!(evasion_factor, expectation);
        assert!(evasion_factor.is_finite());
    }
}
