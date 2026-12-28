use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct MorphMirror {
    ability: ObjectIdentity,
    morph_unit: ObjectIdentity,
}

impl Layer for MorphMirror {
    type Layer = DomainLayer;
}

impl ValueObject for MorphMirror {}

impl MorphMirror {
    pub const MIRRORS: [Self; 1] = [Self {
        ability: ObjectIdentity::new("Aave"),
        morph_unit: ObjectIdentity::new("ubsp"),
    }];

    pub fn ability(&self) -> ObjectIdentity {
        self.ability
    }

    pub fn morph_unit(&self) -> ObjectIdentity {
        self.morph_unit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_form_of_the_destroyer_has_the_section_of_the_destroyer() {
        let [mirror] = MorphMirror::MIRRORS;

        let ability = mirror.ability();

        assert_eq!(ability, ObjectIdentity::new("Aave"));
        assert_eq!(mirror.morph_unit(), ObjectIdentity::new("ubsp"));
    }
}
