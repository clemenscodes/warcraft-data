mod error;

use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
pub use error::ItemClassError;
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

impl TryFrom<&str> for ItemClass {
    type Error = ItemClassError;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        match text {
            "Permanent" => Ok(Self::PermanentItem),
            "Charged" => Ok(Self::ChargedItem),
            "PowerUp" => Ok(Self::PowerUp),
            "Artifact" => Ok(Self::Artifact),
            "Purchasable" => Ok(Self::PurchasableItem),
            "Campaign" => Ok(Self::CampaignItem),
            "Miscellaneous" => Ok(Self::MiscellaneousItem),
            _ => Err(ItemClassError::from(text)),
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

    #[test]
    fn every_class_of_the_game_is_made_of_the_text_it_reads_as() {
        let texts = [
            "Permanent",
            "Charged",
            "PowerUp",
            "Artifact",
            "Purchasable",
            "Campaign",
            "Miscellaneous",
        ];

        let classes = texts.map(ItemClass::try_from);

        let labels = classes.map(|class| class.map(|class| class.to_string()));
        assert_eq!(labels, texts.map(|text| Ok(String::from(text))));
    }

    #[test]
    fn a_text_that_names_no_class_is_an_error() {
        let texts = ["NotAClass", "Unknown", "Any"];

        let classes = texts.map(ItemClass::try_from);

        assert_eq!(classes, texts.map(|text| Err(ItemClassError::from(text))));
    }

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
