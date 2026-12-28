use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum Representation {
    Content,
    Image,
}

impl Layer for Representation {
    type Layer = ApplicationLayer;
}
