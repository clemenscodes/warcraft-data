use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum CardContext {
    #[default]
    CommandCard,
    ResearchMenu,
}

impl Layer for CardContext {
    type Layer = DomainLayer;
}

impl ValueObject for CardContext {}
