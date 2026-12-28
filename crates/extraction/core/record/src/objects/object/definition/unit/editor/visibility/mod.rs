use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum EditorVisibility {
    #[default]
    Visibility,
    Concealment,
}

impl Layer for EditorVisibility {
    type Layer = DomainLayer;
}

impl ValueObject for EditorVisibility {}

impl From<bool> for EditorVisibility {
    fn from(flag: bool) -> Self {
        match flag {
            true => Self::Visibility,
            false => Self::Concealment,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flag_makes_the_visibility_in_the_editor() {
        let flags = [true, false];

        let visibilities = flags.map(EditorVisibility::from);

        assert_eq!(
            visibilities,
            [EditorVisibility::Visibility, EditorVisibility::Concealment]
        );
    }
}
