use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::objects::object::definition::unit::editor;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum EditorPresence {
    #[default]
    Presence,
    Absence,
}

impl Layer for EditorPresence {
    type Layer = ApplicationLayer;
}

impl From<editor::EditorPresence> for EditorPresence {
    fn from(editor_presence: editor::EditorPresence) -> Self {
        match editor_presence {
            editor::EditorPresence::Presence => Self::Presence,
            editor::EditorPresence::Absence => Self::Absence,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_editor_presence_of_the_core_has_its_counterpart() {
        let editor_presences = [
            editor::EditorPresence::Presence,
            editor::EditorPresence::Absence,
        ];

        let counterparts = editor_presences.map(EditorPresence::from);

        assert_eq!(
            counterparts,
            [EditorPresence::Presence, EditorPresence::Absence,]
        );
    }
}
