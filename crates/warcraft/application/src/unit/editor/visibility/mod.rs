use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum EditorVisibility {
    #[default]
    Visibility,
    Concealment,
}

impl Layer for EditorVisibility {
    type Layer = ApplicationLayer;
}

impl From<EditorVisibility> for warcraft_core_unit::EditorVisibility {
    fn from(editor_visibility: EditorVisibility) -> Self {
        match editor_visibility {
            EditorVisibility::Visibility => Self::Visibility,
            EditorVisibility::Concealment => Self::Concealment,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_editor_visibility_is_translated_into_its_counterpart_of_the_core() {
        let editor_visibilities = [EditorVisibility::Visibility, EditorVisibility::Concealment];

        let counterparts = editor_visibilities.map(warcraft_core_unit::EditorVisibility::from);

        let expectation = [
            warcraft_core_unit::EditorVisibility::Visibility,
            warcraft_core_unit::EditorVisibility::Concealment,
        ];
        assert_eq!(counterparts, expectation);
    }
}
