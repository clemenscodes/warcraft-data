use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum EditorPresence {
    #[default]
    Presence,
    Absence,
}

impl Layer for EditorPresence {
    type Layer = DomainLayer;
}

impl ValueObject for EditorPresence {}

impl From<bool> for EditorPresence {
    fn from(flag: bool) -> Self {
        match flag {
            true => Self::Presence,
            false => Self::Absence,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flag_makes_the_presence_in_the_editor() {
        let flags = [true, false];

        let presences = flags.map(EditorPresence::from);

        assert_eq!(
            presences,
            [EditorPresence::Presence, EditorPresence::Absence]
        );
    }
}
