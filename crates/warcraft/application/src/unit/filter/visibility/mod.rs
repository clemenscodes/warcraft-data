mod placeholder;
mod variant;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
pub use placeholder::PlaceholderVisibility;
pub use variant::VariantVisibility;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct UnitVisibility {
    placeholder_visibility: PlaceholderVisibility,
    variant_visibility: VariantVisibility,
}

impl Layer for UnitVisibility {
    type Layer = ApplicationLayer;
}

impl From<(PlaceholderVisibility, VariantVisibility)> for UnitVisibility {
    fn from(
        (placeholder_visibility, variant_visibility): (PlaceholderVisibility, VariantVisibility),
    ) -> Self {
        Self {
            placeholder_visibility,
            variant_visibility,
        }
    }
}

impl UnitVisibility {
    pub fn placeholder_visibility(&self) -> PlaceholderVisibility {
        self.placeholder_visibility
    }

    pub fn variant_visibility(&self) -> VariantVisibility {
        self.variant_visibility
    }
}
