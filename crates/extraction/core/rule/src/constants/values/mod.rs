use crate::thousandths::Thousandths;
use alloc::string::String;
use alloc::vec::Vec;
use core::str::FromStr;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::gameplay_constants::damage_matrix::DamageEffectiveness;
use extraction_core_record::quantity::Multiplier;
use extraction_core_section::text::{HeaderSyntax, SectionedText, SourceText};

const SEPARATOR: char = ',';
const STANDARD_THOUSANDTHS: u32 = 1000;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct ConstantValues {
    values: Vec<(String, String)>,
}

impl Layer for ConstantValues {
    type Layer = DomainLayer;
}

impl ValueObject for ConstantValues {}

impl ConstantValues {
    pub(crate) fn maybe_count(&self, key_text: &str) -> Option<u32> {
        self.filter_values(key_text)
            .flat_map(u32::from_str)
            .next_back()
    }

    pub(crate) fn maybe_multiplier(&self, key_text: &str) -> Option<Multiplier> {
        self.filter_values(key_text)
            .flat_map(f32::from_str)
            .next_back()
            .map(Self::convert_quantity)
    }

    pub(crate) fn maybe_effectiveness(&self, key_text: &str) -> Option<DamageEffectiveness> {
        let value = self.filter_values(key_text).next_back()?;
        let mut quantities = value.split(SEPARATOR).map(str::trim).map(f32::from_str);
        let multipliers = core::array::from_fn(|_| {
            quantities
                .next()
                .into_iter()
                .flatten()
                .map(Self::convert_quantity)
                .next()
                .unwrap_or(Multiplier::from(STANDARD_THOUSANDTHS))
        });
        Some(DamageEffectiveness { multipliers })
    }

    pub(crate) fn has_multiplier(&self, key_text: &str) -> bool {
        self.filter_values(key_text)
            .flat_map(|value| value.split(SEPARATOR))
            .any(|quantity_text| quantity_text.trim().parse::<f32>().is_ok())
    }

    fn filter_values(&self, key_text: &str) -> impl DoubleEndedIterator<Item = &str> {
        self.values
            .iter()
            .filter(move |(key, _)| key == key_text)
            .map(|(_, value)| value.as_str())
    }

    fn convert_quantity(quantity: f32) -> Multiplier {
        let thousandths = Thousandths::from(quantity);
        Multiplier::from(u32::from(thousandths))
    }
}

impl From<&SourceText> for ConstantValues {
    fn from(source_text: &SourceText) -> Self {
        let values = SectionedText::from((source_text, HeaderSyntax::LineEnd))
            .chain_assignments()
            .map(|assignment| {
                let key = String::from(assignment.key().trimmed_text());
                let value = String::from(assignment.value().strip_remark());
                (key, value)
            })
            .collect();
        Self { values }
    }
}
