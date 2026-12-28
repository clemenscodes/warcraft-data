use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SelectionExtraction<SelectionType> {
    selection: SelectionType,
}

impl<SelectionType> Layer for SelectionExtraction<SelectionType> {
    type Layer = ApplicationLayer;
}

impl<SelectionType> SelectionExtraction<SelectionType> {
    pub(crate) fn selection(&self) -> &SelectionType {
        &self.selection
    }
}

impl<SelectionType> From<SelectionType> for SelectionExtraction<SelectionType> {
    fn from(selection: SelectionType) -> Self {
        Self { selection }
    }
}
