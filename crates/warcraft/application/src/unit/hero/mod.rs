use crate::unit::PrimaryAttribute;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct HeroAttributes {
    attributes: warcraft_core_unit::HeroAttributes,
}

impl Layer for HeroAttributes {
    type Layer = ApplicationLayer;
}

impl ReadModel for HeroAttributes {}

impl HeroAttributes {
    pub fn primary_attribute(&self) -> PrimaryAttribute {
        PrimaryAttribute::from(self.attributes.primary_attribute())
    }
}

impl From<warcraft_core_unit::HeroAttributes> for HeroAttributes {
    fn from(attributes: warcraft_core_unit::HeroAttributes) -> Self {
        Self { attributes }
    }
}

impl From<HeroAttributes> for warcraft_core_unit::HeroAttributes {
    fn from(hero_attributes: HeroAttributes) -> Self {
        hero_attributes.attributes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::record::object::definition::unit::hero::HeroRecord;

    #[test]
    fn a_hero_has_the_primary_attribute_of_its_record() {
        let record = HeroRecord {
            primary_attribute: PrimaryAttribute::Agility,
            ..HeroRecord::default()
        };
        let core_attributes = warcraft_core_unit::HeroAttributes::from(record);

        let attributes = HeroAttributes::from(core_attributes);

        assert_eq!(attributes.primary_attribute(), PrimaryAttribute::Agility);
    }
}
