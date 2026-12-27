use domain_driven_design_core::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub(crate) enum SearchResult {
    Containment,
    Similarity,
    #[default]
    Difference,
}

impl Layer for SearchResult {
    type Layer = ApplicationLayer;
}
