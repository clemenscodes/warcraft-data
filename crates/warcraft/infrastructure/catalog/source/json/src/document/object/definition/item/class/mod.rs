use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::item::ItemClass;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(remote = "ItemClass", rename_all = "snake_case")]
pub enum ItemClassDocument {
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

impl Layer for ItemClassDocument {
    type Layer = InfrastructureLayer;
}
