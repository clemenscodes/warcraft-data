use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_identity::ObjectIdentity;

const CONCEALED_ABILITIES: [UnitAbility; 2] = [
    UnitAbility {
        unit: ObjectIdentity::new("hphx"),
        ability: ObjectIdentity::new("Apxf"),
    },
    UnitAbility {
        unit: ObjectIdentity::new("egol"),
        ability: ObjectIdentity::new("Aenc"),
    },
];

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct UnitAbility {
    unit: ObjectIdentity,
    ability: ObjectIdentity,
}

impl Layer for UnitAbility {
    type Layer = DomainLayer;
}

impl ValueObject for UnitAbility {}

impl From<(ObjectIdentity, ObjectIdentity)> for UnitAbility {
    fn from((unit, ability): (ObjectIdentity, ObjectIdentity)) -> Self {
        Self { unit, ability }
    }
}

impl UnitAbility {
    pub fn unit(&self) -> ObjectIdentity {
        self.unit
    }

    pub fn ability(&self) -> ObjectIdentity {
        self.ability
    }

    pub fn has_concealment(&self) -> bool {
        CONCEALED_ABILITIES.contains(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_concealment_applies_to_one_unit_and_one_ability() {
        let units = ["hphx", "hpea", "egol"].map(ObjectIdentity::new);
        let ability = ObjectIdentity::new("Apxf");

        let concealments = units.map(|unit| UnitAbility::from((unit, ability)).has_concealment());

        assert_eq!(concealments, [true, false, false]);
    }

    #[test]
    fn a_unit_ability_contains_its_unit_and_its_ability() {
        let [unit, ability] = ["egol", "Aenc"].map(ObjectIdentity::new);

        let unit_ability = UnitAbility::from((unit, ability));

        assert_eq!(unit_ability.unit(), unit);
        assert_eq!(unit_ability.ability(), ability);
        assert!(unit_ability.has_concealment());
    }
}
