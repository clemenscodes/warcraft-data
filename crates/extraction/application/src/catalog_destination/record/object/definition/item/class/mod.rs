use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::objects::object::definition::item::class;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum ItemClass {
    PermanentItem,
    ChargedItem,
    PowerUp,
    Artifact,
    #[default]
    PurchasableItem,
    CampaignItem,
    MiscellaneousItem,
}

impl Layer for ItemClass {
    type Layer = ApplicationLayer;
}

impl From<class::ItemClass> for ItemClass {
    fn from(item_class: class::ItemClass) -> Self {
        match item_class {
            class::ItemClass::PermanentItem => Self::PermanentItem,
            class::ItemClass::ChargedItem => Self::ChargedItem,
            class::ItemClass::PowerUp => Self::PowerUp,
            class::ItemClass::Artifact => Self::Artifact,
            class::ItemClass::PurchasableItem => Self::PurchasableItem,
            class::ItemClass::CampaignItem => Self::CampaignItem,
            class::ItemClass::MiscellaneousItem => Self::MiscellaneousItem,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_item_class_of_the_core_has_its_counterpart() {
        let item_classes = [
            class::ItemClass::PermanentItem,
            class::ItemClass::ChargedItem,
            class::ItemClass::PowerUp,
            class::ItemClass::Artifact,
            class::ItemClass::PurchasableItem,
            class::ItemClass::CampaignItem,
            class::ItemClass::MiscellaneousItem,
        ];

        let counterparts = item_classes.map(ItemClass::from);

        assert_eq!(
            counterparts,
            [
                ItemClass::PermanentItem,
                ItemClass::ChargedItem,
                ItemClass::PowerUp,
                ItemClass::Artifact,
                ItemClass::PurchasableItem,
                ItemClass::CampaignItem,
                ItemClass::MiscellaneousItem,
            ]
        );
    }
}
