mod effect;

use crate::catalog::Catalog;
use crate::custom_keys::CustomKeys;
use crate::layout::GridLayout;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
pub use effect::LayoutChange;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct LayoutAssignment {
    content: keybind_core_modification::layout::LayoutAssignment,
}

impl Layer for LayoutAssignment {
    type Layer = ApplicationLayer;
}

impl From<GridLayout> for LayoutAssignment {
    fn from(grid_layout: GridLayout) -> Self {
        let core_layout = keybind_core_layout::GridLayout::from(grid_layout);
        Self {
            content: keybind_core_modification::layout::LayoutAssignment::from(core_layout),
        }
    }
}

impl LayoutAssignment {
    pub fn change_keys(&self, catalog: &Catalog, custom_keys: CustomKeys) -> LayoutChange {
        let core_keys = keybind_core_custom_keys::CustomKeys::from(custom_keys);
        let layout_change = self.content.change_keys(catalog.content(), core_keys);
        LayoutChange::from(&layout_change)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::tests::fixture::catalog_factory;

    #[test]
    fn every_button_gets_the_letter_of_its_cell() {
        let catalog = catalog_factory();
        let custom_keys = CustomKeys::from((&catalog, "[AHhb]\nHotkey=T\nButtonpos=0,0\n"));
        let layout_assignment = LayoutAssignment::from(GridLayout::default());

        let layout_change = layout_assignment.change_keys(&catalog, custom_keys);

        let text = layout_change.custom_keys().to_string();
        assert_eq!(text, "[AHhb]\nHotkey=Q\nButtonpos=0,0\n\n");
        assert_eq!(layout_change.change_count(), 1);
    }
}
