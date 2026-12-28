use crate::translation::object::definition::unit::mana_pool::ManaPoolTranslation;
use domain_driven_design_application::anti_corruption_layer::AntiCorruptionLayer;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use extraction_application::catalog_destination::record::object::definition::unit::hero;
use extraction_application::catalog_destination::record::object::definition::unit::hero::base::AttributeBase;
use extraction_application::catalog_destination::record::object::definition::unit::hero::growth::AttributeGrowth;
use extraction_application::catalog_destination::record::object::definition::unit::hero::primary_attribute;
use warcraft_application::catalog::record::object::definition::unit::hero::HeroRecord;
use warcraft_application::catalog::record::object::definition::unit::hero::base::AttributeBaseRecord;
use warcraft_application::catalog::record::object::definition::unit::hero::growth::AttributeGrowthRecord;
use warcraft_application::catalog::record::object::definition::unit::mana_pool::ManaPoolRecord;
use warcraft_application::unit::PrimaryAttribute;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct HeroTranslation {
    hero_attributes: hero::HeroAttributes,
}

impl Layer for HeroTranslation {
    type Layer = InfrastructureLayer;
}

impl AntiCorruptionLayer for HeroTranslation {}

impl From<hero::HeroAttributes> for HeroTranslation {
    fn from(hero_attributes: hero::HeroAttributes) -> Self {
        Self { hero_attributes }
    }
}

impl HeroTranslation {
    fn translate_primary_attribute(
        primary_attribute: primary_attribute::PrimaryAttribute,
    ) -> PrimaryAttribute {
        match primary_attribute {
            primary_attribute::PrimaryAttribute::Strength => PrimaryAttribute::Strength,
            primary_attribute::PrimaryAttribute::Agility => PrimaryAttribute::Agility,
            primary_attribute::PrimaryAttribute::Intelligence => PrimaryAttribute::Intelligence,
        }
    }

    fn translate_base(base: AttributeBase) -> AttributeBaseRecord {
        let AttributeBase {
            strength,
            agility,
            intelligence,
        } = base;
        AttributeBaseRecord {
            strength,
            agility,
            intelligence,
        }
    }

    fn translate_growth(growth: AttributeGrowth) -> AttributeGrowthRecord {
        let AttributeGrowth {
            strength,
            agility,
            intelligence,
        } = growth;
        AttributeGrowthRecord {
            strength,
            agility,
            intelligence,
        }
    }
}

impl From<HeroTranslation> for HeroRecord {
    fn from(translation: HeroTranslation) -> Self {
        let hero::HeroAttributes {
            mana_pool,
            base,
            growth,
            primary_attribute,
        } = translation.hero_attributes;
        let mana_pool = ManaPoolTranslation::from(mana_pool);
        Self {
            primary_attribute: HeroTranslation::translate_primary_attribute(primary_attribute),
            base: HeroTranslation::translate_base(base),
            growth: HeroTranslation::translate_growth(growth),
            mana_pool: ManaPoolRecord::from(mana_pool),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_primary_attribute_has_its_counterpart() {
        let primary_attributes = [
            primary_attribute::PrimaryAttribute::Strength,
            primary_attribute::PrimaryAttribute::Agility,
            primary_attribute::PrimaryAttribute::Intelligence,
        ];

        let counterparts = primary_attributes.map(HeroTranslation::translate_primary_attribute);

        let expectation = [
            PrimaryAttribute::Strength,
            PrimaryAttribute::Agility,
            PrimaryAttribute::Intelligence,
        ];
        assert_eq!(counterparts, expectation);
    }
}
