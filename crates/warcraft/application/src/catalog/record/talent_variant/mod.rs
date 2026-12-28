use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TalentVariantRecord<'text> {
    pub talent: &'text str,
    pub base_ability: &'text str,
}

impl Layer for TalentVariantRecord<'_> {
    type Layer = ApplicationLayer;
}
