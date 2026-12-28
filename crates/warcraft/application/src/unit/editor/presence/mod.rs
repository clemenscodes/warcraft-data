use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum EditorPresence {
    #[default]
    Presence,
    Absence,
}

impl Layer for EditorPresence {
    type Layer = ApplicationLayer;
}

impl From<EditorPresence> for warcraft_core_unit::EditorPresence {
    fn from(editor_presence: EditorPresence) -> Self {
        match editor_presence {
            EditorPresence::Presence => Self::Presence,
            EditorPresence::Absence => Self::Absence,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_editor_presence_is_translated_into_its_counterpart_of_the_core() {
        let editor_presences = [EditorPresence::Presence, EditorPresence::Absence];

        let counterparts = editor_presences.map(warcraft_core_unit::EditorPresence::from);

        let expectation = [
            warcraft_core_unit::EditorPresence::Presence,
            warcraft_core_unit::EditorPresence::Absence,
        ];
        assert_eq!(counterparts, expectation);
    }
}
