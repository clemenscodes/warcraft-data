use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum VariantVisibility {
    #[default]
    Concealment,
    Visibility,
}

impl Layer for VariantVisibility {
    type Layer = ApplicationLayer;
}

impl From<bool> for VariantVisibility {
    fn from(visibility: bool) -> Self {
        match visibility {
            false => Self::Concealment,
            true => Self::Visibility,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_decision_states_the_visibility_of_the_variants() {
        let visibilities = [false, true].map(VariantVisibility::from);

        let expectation = [
            VariantVisibility::Concealment,
            VariantVisibility::Visibility,
        ];
        assert_eq!(visibilities, expectation);
        assert_eq!(VariantVisibility::default(), VariantVisibility::Concealment);
    }
}
