use domain_driven_design_application::anti_corruption_layer::AntiCorruptionLayer;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use extraction_application::catalog_destination::record::object::definition::item;
use extraction_application::catalog_destination::record::object::definition::item::class;
use warcraft_application::catalog::record::object::definition::item::ItemRecord;
use warcraft_application::item::ItemClass;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct ItemTranslation<'record> {
    item: &'record item::ItemRecord,
}

impl Layer for ItemTranslation<'_> {
    type Layer = InfrastructureLayer;
}

impl AntiCorruptionLayer for ItemTranslation<'_> {}

impl<'record> From<&'record item::ItemRecord> for ItemTranslation<'record> {
    fn from(item: &'record item::ItemRecord) -> Self {
        Self { item }
    }
}

impl ItemTranslation<'_> {
    fn translate_class(class: class::ItemClass) -> ItemClass {
        match class {
            class::ItemClass::PermanentItem => ItemClass::PermanentItem,
            class::ItemClass::ChargedItem => ItemClass::ChargedItem,
            class::ItemClass::PowerUp => ItemClass::PowerUp,
            class::ItemClass::Artifact => ItemClass::Artifact,
            class::ItemClass::PurchasableItem => ItemClass::PurchasableItem,
            class::ItemClass::CampaignItem => ItemClass::CampaignItem,
            class::ItemClass::MiscellaneousItem => ItemClass::MiscellaneousItem,
        }
    }
}

impl<'record> From<ItemTranslation<'record>> for ItemRecord<'record> {
    fn from(translation: ItemTranslation<'record>) -> Self {
        let item::ItemRecord {
            class,
            abilities,
            cooldown_group,
        } = translation.item;
        Self {
            class: ItemTranslation::translate_class(*class),
            abilities: abilities.iter().map(String::as_str).collect(),
            cooldown_group: cooldown_group.as_deref(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_has_its_counterpart() {
        let classes = [
            class::ItemClass::PermanentItem,
            class::ItemClass::ChargedItem,
            class::ItemClass::PowerUp,
            class::ItemClass::Artifact,
            class::ItemClass::PurchasableItem,
            class::ItemClass::CampaignItem,
            class::ItemClass::MiscellaneousItem,
        ];

        let counterparts = classes.map(ItemTranslation::translate_class);

        let expectation = [
            ItemClass::PermanentItem,
            ItemClass::ChargedItem,
            ItemClass::PowerUp,
            ItemClass::Artifact,
            ItemClass::PurchasableItem,
            ItemClass::CampaignItem,
            ItemClass::MiscellaneousItem,
        ];
        assert_eq!(counterparts, expectation);
    }
}
