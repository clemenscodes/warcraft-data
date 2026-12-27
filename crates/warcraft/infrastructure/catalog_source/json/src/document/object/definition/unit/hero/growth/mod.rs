use crate::document::default_value::DefaultValue;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_quantity::GrowthRate;
use warcraft_core_unit::AttributeGrowth;

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Deserialize, Serialize,
)]
#[serde(default, deny_unknown_fields)]
pub struct AttributeGrowthRecord {
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub strength: u32,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub agility: u32,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub intelligence: u32,
}

impl Layer for AttributeGrowthRecord {
    type Layer = InfrastructureLayer;
}

impl From<AttributeGrowth> for AttributeGrowthRecord {
    fn from(growth: AttributeGrowth) -> Self {
        Self {
            strength: growth.strength().thousandth_count(),
            agility: growth.agility().thousandth_count(),
            intelligence: growth.intelligence().thousandth_count(),
        }
    }
}

impl From<AttributeGrowthRecord> for AttributeGrowth {
    fn from(record: AttributeGrowthRecord) -> Self {
        let AttributeGrowthRecord {
            strength,
            agility,
            intelligence,
        } = record;
        let strength_growth = GrowthRate::from(strength);
        let agility_growth = GrowthRate::from(agility);
        let intelligence_growth = GrowthRate::from(intelligence);
        Self::from((strength_growth, agility_growth, intelligence_growth))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_attribute_growth_reads_from_its_text() {
        let text = r#"{"strength":2700,"agility":1500,"intelligence":1800}"#;
        let strength_growth = GrowthRate::from(2700);
        let agility_growth = GrowthRate::from(1500);
        let intelligence_growth = GrowthRate::from(1800);
        let definition = AttributeGrowth::from((
            strength_growth,
            agility_growth,
            intelligence_growth,
        ));

        let record: AttributeGrowthRecord = serde_json::from_str(text).unwrap();

        assert_eq!(AttributeGrowth::from(record), definition);
    }

    #[test]
    fn an_attribute_growth_serializes_as_its_text() {
        let strength_growth = GrowthRate::from(2700);
        let agility_growth = GrowthRate::from(1500);
        let intelligence_growth = GrowthRate::from(1800);
        let definition = AttributeGrowth::from((
            strength_growth,
            agility_growth,
            intelligence_growth,
        ));

        let record = AttributeGrowthRecord::from(definition);

        let text = serde_json::to_string(&record).unwrap();
        assert_eq!(
            text,
            r#"{"strength":2700,"agility":1500,"intelligence":1800}"#
        );
    }
}
