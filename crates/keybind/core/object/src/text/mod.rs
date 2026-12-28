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

    pub fn maybe_off_tip(&self) -> Option<&str> {
        self.blueprint.off_tip.as_deref()
    }

    pub fn maybe_off_ubertip(&self) -> Option<&str> {
        self.blueprint.off_ubertip.as_deref()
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
            ..ObjectTextBlueprint::default()
        };

        let text = ObjectText::from(blueprint);

        assert_eq!(text.tip_levels(), ["tip one", "tip two"]);
        assert_eq!(text.ubertip_levels(), ["ubertip"]);
        assert_eq!(text.maybe_off_tip(), None);
    }

    #[test]
    fn a_text_contains_the_tooltip_of_the_off_state() {
        let blueprint = ObjectTextBlueprint {
            off_tip: Some(String::from("off tip")),
            off_ubertip: Some(String::from("off ubertip")),
            ..ObjectTextBlueprint::default()
        };

        let text = ObjectText::from(blueprint);

        assert_eq!(text.maybe_off_tip(), Some("off tip"));
        assert_eq!(text.maybe_off_ubertip(), Some("off ubertip"));
    }
}
