use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct TalentVariant {
    talent: ObjectIdentity,
    base_ability: ObjectIdentity,
}

impl Layer for TalentVariant {
    type Layer = DomainLayer;
}

impl ValueObject for TalentVariant {}

impl TalentVariant {
    pub fn talent(&self) -> ObjectIdentity {
        self.talent
    }

    pub fn base_ability(&self) -> ObjectIdentity {
        self.base_ability
    }
}

impl From<(ObjectIdentity, ObjectIdentity)> for TalentVariant {
    fn from((talent, base_ability): (ObjectIdentity, ObjectIdentity)) -> Self {
        Self {
            talent,
            base_ability,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_variant_contains_the_talent_and_the_ability_it_replaces() {
        let talent = ObjectIdentity::new("AHq1");
        let base_ability = ObjectIdentity::new("AHgh");

        let talent_variant = TalentVariant::from((talent, base_ability));

        assert_eq!(talent_variant.talent(), talent);
        assert_eq!(talent_variant.base_ability().text(), "AHgh");
    }
}
