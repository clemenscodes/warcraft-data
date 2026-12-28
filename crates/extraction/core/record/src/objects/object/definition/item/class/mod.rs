mod error;

use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use error::ItemClassError;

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
    type Layer = DomainLayer;
}

impl ValueObject for ItemClass {}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_text_of_the_game_makes_its_class() {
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

        let expectation = [
            ItemClass::PermanentItem,
            ItemClass::ChargedItem,
            ItemClass::PowerUp,
            ItemClass::Artifact,
            ItemClass::PurchasableItem,
            ItemClass::CampaignItem,
            ItemClass::MiscellaneousItem,
        ];
        assert_eq!(classes, expectation.map(Ok));
    }

    #[test]
    fn a_text_that_names_no_class_is_an_error() {
        let texts = ["NotAClass", "Unknown", "Any"];

        let classes = texts.map(ItemClass::try_from);

        assert_eq!(classes, texts.map(|text| Err(ItemClassError::from(text))));
    }

    #[test]
    fn the_default_class_is_the_purchasable_item() {
        let class = ItemClass::default();

        assert_eq!(class, ItemClass::PurchasableItem);
    }
}
