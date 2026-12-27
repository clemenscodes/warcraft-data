use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_item::ItemClass;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "ItemClass", rename_all = "snake_case")]
pub enum ItemClassRecord {
    PermanentItem,
    ChargedItem,
    PowerUp,
    Artifact,
    PurchasableItem,
    CampaignItem,
    MiscellaneousItem,
    UnknownItem,
    AnyItem,
}

impl Layer for ItemClassRecord {
    type Layer = InfrastructureLayer;
}
