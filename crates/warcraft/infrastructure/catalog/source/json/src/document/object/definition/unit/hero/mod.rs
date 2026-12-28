pub mod base;
pub mod growth;
pub mod primary_attribute;

use crate::document::default_value::DefaultValue;
use crate::document::object::definition::unit::mana_pool::ManaPoolDocument;
use base::AttributeBaseDocument;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use growth::AttributeGrowthDocument;
use primary_attribute::PrimaryAttributeDocument;
use serde::{Deserialize, Serialize};
use warcraft_application::catalog::record::object::definition::unit::hero::HeroRecord;
use warcraft_application::catalog::record::object::definition::unit::hero::base::AttributeBaseRecord;
use warcraft_application::catalog::record::object::definition::unit::hero::growth::AttributeGrowthRecord;
use warcraft_application::catalog::record::object::definition::unit::mana_pool::ManaPoolRecord;
use warcraft_application::unit::PrimaryAttribute;

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Deserialize, Serialize,
)]
#[serde(default, deny_unknown_fields)]
pub struct HeroDocument {
    #[serde(with = "PrimaryAttributeDocument")]
    pub primary_attribute: PrimaryAttribute,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub base: AttributeBaseDocument,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub growth: AttributeGrowthDocument,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub mana_pool: ManaPoolDocument,
}

impl Layer for HeroDocument {
    type Layer = InfrastructureLayer;
}

impl From<HeroRecord> for HeroDocument {
    fn from(record: HeroRecord) -> Self {
        let HeroRecord {
            primary_attribute,
            base,
            growth,
            mana_pool,
        } = record;
        Self {
            primary_attribute,
            base: AttributeBaseDocument::from(base),
            growth: AttributeGrowthDocument::from(growth),
            mana_pool: ManaPoolDocument::from(mana_pool),
        }
    }
}

impl From<HeroDocument> for HeroRecord {
    fn from(document: HeroDocument) -> Self {
        let HeroDocument {
            primary_attribute,
            base,
            growth,
            mana_pool,
        } = document;
        Self {
            primary_attribute,
            base: AttributeBaseRecord::from(base),
            growth: AttributeGrowthRecord::from(growth),
            mana_pool: ManaPoolRecord::from(mana_pool),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOCUMENT_TEXT: &str = r#"{"primary_attribute":"agility","base":{"agility":22},"growth":{"agility":1750},"mana_pool":{"mana":225}}"#;

    mod fixture {
        use super::*;

        pub(super) fn record_factory() -> HeroRecord {
            HeroRecord {
                primary_attribute: PrimaryAttribute::Agility,
                base: AttributeBaseRecord {
                    agility: 22,
                    ..AttributeBaseRecord::default()
                },
                growth: AttributeGrowthRecord {
                    agility: 1750,
                    ..AttributeGrowthRecord::default()
                },
                mana_pool: ManaPoolRecord {
                    mana: 225,
                    regeneration: 0,
                },
            }
        }
    }

    #[test]
    fn a_hero_reads_from_its_text() {
        let record = fixture::record_factory();

        let document: HeroDocument = serde_json::from_str(DOCUMENT_TEXT).unwrap();

        assert_eq!(HeroRecord::from(document), record);
    }

    #[test]
    fn a_hero_serializes_as_its_text() {
        let record = fixture::record_factory();

        let document = HeroDocument::from(record);

        let text = serde_json::to_string(&document).unwrap();
        assert_eq!(text, DOCUMENT_TEXT);
    }
}
