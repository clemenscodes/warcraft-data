use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum RegenerationType {
    #[default]
    AnyTime,
    Night,
    Blight,
    Absence,
}

impl Layer for RegenerationType {
    type Layer = DomainLayer;
}

impl ValueObject for RegenerationType {}
