use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use keybind_core_ability::TalentVariant;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct TalentVariantRecord {
    pub talent: ObjectIdentity,
    pub base_ability: ObjectIdentity,
}

impl Layer for TalentVariantRecord {
    type Layer = ApplicationLayer;
}

impl From<TalentVariantRecord> for TalentVariant {
    fn from(talent_variant_record: TalentVariantRecord) -> Self {
        let TalentVariantRecord {
            talent,
            base_ability,
        } = talent_variant_record;
        let talent = keybind_core_identity::ObjectIdentity::from(talent);
        let base_ability = keybind_core_identity::ObjectIdentity::from(base_ability);
        Self::from((talent, base_ability))
    }
}
