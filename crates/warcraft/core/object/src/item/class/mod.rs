use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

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
    type Layer = DomainLayer;
}

impl ValueObject for ItemClass {}

impl From<u8> for ItemClass {
    fn from(index: u8) -> Self {
        match index {
            0 => Self::PermanentItem,
            1 => Self::ChargedItem,
            2 => Self::PowerUp,
            3 => Self::Artifact,
            4 => Self::PurchasableItem,
            5 => Self::CampaignItem,
            6 => Self::MiscellaneousItem,
            7 => Self::UnknownItem,
            8 => Self::AnyItem,
            _ => Self::default(),
        }
    }
}

impl fmt::Display for ItemClass {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::PermanentItem => "Permanent",
            Self::ChargedItem => "Charged",
            Self::PowerUp => "PowerUp",
            Self::Artifact => "Artifact",
            Self::PurchasableItem => "Purchasable",
            Self::CampaignItem => "Campaign",
            Self::MiscellaneousItem => "Miscellaneous",
            Self::UnknownItem => "Unknown",
            Self::AnyItem => "Any",
        };
        formatter.write_str(label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn every_index_makes_its_class_and_a_foreign_index_the_default() {
        let indexes: [u8; 10] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];

        let labels = indexes.map(|index| ItemClass::from(index).to_string());

        let expectation = [
            "Permanent",
            "Charged",
            "PowerUp",
            "Artifact",
            "Purchasable",
            "Campaign",
            "Miscellaneous",
            "Unknown",
            "Any",
            "Purchasable",
        ];
        assert_eq!(labels, expectation);
    }

    #[test]
    fn the_default_class_is_the_purchasable_item() {
        let class = ItemClass::default();

        assert_eq!(class, ItemClass::PurchasableItem);
    }
}
