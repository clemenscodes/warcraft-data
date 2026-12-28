use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::objects::object::definition::unit::editor;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum EditorVisibility {
    #[default]
    Visibility,
    Concealment,
}

impl Layer for EditorVisibility {
    type Layer = ApplicationLayer;
}

impl From<editor::EditorVisibility> for EditorVisibility {
    fn from(editor_visibility: editor::EditorVisibility) -> Self {
        match editor_visibility {
            editor::EditorVisibility::Visibility => Self::Visibility,
            editor::EditorVisibility::Concealment => Self::Concealment,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_editor_visibility_of_the_core_has_its_counterpart() {
        let editor_visibilities = [
            editor::EditorVisibility::Visibility,
            editor::EditorVisibility::Concealment,
        ];

        let counterparts = editor_visibilities.map(EditorVisibility::from);

        assert_eq!(
            counterparts,
            [EditorVisibility::Visibility, EditorVisibility::Concealment,]
        );
    }
}
