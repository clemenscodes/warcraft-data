mod blueprint;

use alloc::string::String;
pub use blueprint::ObjectTextBlueprint;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ObjectText {
    blueprint: ObjectTextBlueprint,
}

impl Layer for ObjectText {
    type Layer = DomainLayer;
}

impl ValueObject for ObjectText {}

impl From<ObjectTextBlueprint> for ObjectText {
    fn from(blueprint: ObjectTextBlueprint) -> Self {
        Self { blueprint }
    }
}

impl ObjectText {
    pub fn tip_levels(&self) -> &[String] {
        &self.blueprint.tip_levels
    }

    pub fn ubertip_levels(&self) -> &[String] {
        &self.blueprint.ubertip_levels
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn a_text_contains_the_tooltip_of_every_level() {
        let blueprint = ObjectTextBlueprint {
            tip_levels: ["tip one", "tip two"].map(String::from).to_vec(),
            ubertip_levels: vec![String::from("ubertip")],
        };

        let text = ObjectText::from(blueprint);

        assert_eq!(text.tip_levels(), ["tip one", "tip two"]);
        assert_eq!(text.ubertip_levels(), ["ubertip"]);
    }
}
