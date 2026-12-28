use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum PlaceholderVisibility {
    #[default]
    Concealment,
    Visibility,
}

impl Layer for PlaceholderVisibility {
    type Layer = ApplicationLayer;
}

impl From<bool> for PlaceholderVisibility {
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
    fn a_decision_states_the_visibility_of_the_placeholders() {
        let visibilities = [false, true].map(PlaceholderVisibility::from);

        let expectation = [
            PlaceholderVisibility::Concealment,
            PlaceholderVisibility::Visibility,
        ];
        assert_eq!(visibilities, expectation);
        assert_eq!(
            PlaceholderVisibility::default(),
            PlaceholderVisibility::Concealment
        );
    }
}
