use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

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
    UnknownItem,
    AnyItem,
}

impl Layer for ItemClass {
    type Layer = ApplicationLayer;
}

impl From<ItemClass> for warcraft_core_object::ItemClass {
    fn from(item_class: ItemClass) -> Self {
        match item_class {
            ItemClass::PermanentItem => Self::PermanentItem,
            ItemClass::ChargedItem => Self::ChargedItem,
            ItemClass::PowerUp => Self::PowerUp,
            ItemClass::Artifact => Self::Artifact,
            ItemClass::PurchasableItem => Self::PurchasableItem,
            ItemClass::CampaignItem => Self::CampaignItem,
            ItemClass::MiscellaneousItem => Self::MiscellaneousItem,
            ItemClass::UnknownItem => Self::UnknownItem,
            ItemClass::AnyItem => Self::AnyItem,
        }
    }
}

impl From<warcraft_core_object::ItemClass> for ItemClass {
    fn from(item_class: warcraft_core_object::ItemClass) -> Self {
        match item_class {
            warcraft_core_object::ItemClass::PermanentItem => Self::PermanentItem,
            warcraft_core_object::ItemClass::ChargedItem => Self::ChargedItem,
            warcraft_core_object::ItemClass::PowerUp => Self::PowerUp,
            warcraft_core_object::ItemClass::Artifact => Self::Artifact,
            warcraft_core_object::ItemClass::PurchasableItem => Self::PurchasableItem,
            warcraft_core_object::ItemClass::CampaignItem => Self::CampaignItem,
            warcraft_core_object::ItemClass::MiscellaneousItem => Self::MiscellaneousItem,
            warcraft_core_object::ItemClass::UnknownItem => Self::UnknownItem,
            warcraft_core_object::ItemClass::AnyItem => Self::AnyItem,
        }
    }
}

impl From<u8> for ItemClass {
    fn from(index: u8) -> Self {
        let class = warcraft_core_object::ItemClass::from(index);
        Self::from(class)
    }
}

impl fmt::Display for ItemClass {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let item_class = warcraft_core_object::ItemClass::from(*self);
        fmt::Display::fmt(&item_class, formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_item_class_is_translated_into_its_counterpart_of_the_core() {
        let item_classes = [
            ItemClass::PermanentItem,
            ItemClass::ChargedItem,
            ItemClass::PowerUp,
            ItemClass::Artifact,
            ItemClass::PurchasableItem,
            ItemClass::CampaignItem,
            ItemClass::MiscellaneousItem,
            ItemClass::UnknownItem,
            ItemClass::AnyItem,
        ];

        let counterparts = item_classes.map(warcraft_core_object::ItemClass::from);

        let expectation = [
            warcraft_core_object::ItemClass::PermanentItem,
            warcraft_core_object::ItemClass::ChargedItem,
            warcraft_core_object::ItemClass::PowerUp,
            warcraft_core_object::ItemClass::Artifact,
            warcraft_core_object::ItemClass::PurchasableItem,
            warcraft_core_object::ItemClass::CampaignItem,
            warcraft_core_object::ItemClass::MiscellaneousItem,
            warcraft_core_object::ItemClass::UnknownItem,
            warcraft_core_object::ItemClass::AnyItem,
        ];
        assert_eq!(counterparts, expectation);
        assert_eq!(counterparts.map(ItemClass::from), item_classes);
    }

    #[test]
    fn a_class_has_the_index_of_the_game_and_reads_as_its_label() {
        let index = 3;

        let class = ItemClass::from(index);

        assert_eq!(class, ItemClass::Artifact);
        assert_eq!(class.to_string(), "Artifact");
    }
}
