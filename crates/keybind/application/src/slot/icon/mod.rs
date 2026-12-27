use domain_driven_design_core::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum IconPath {
    CatalogIcon { path: String },
    FileIcon { path: String },
}

impl Layer for IconPath {
    type Layer = ApplicationLayer;
}
