mod representation;

use crate::file_destination::path::DestinationPath;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

pub use representation::Representation;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Target {
    destination_path: DestinationPath,
    representation: Representation,
}

impl Layer for Target {
    type Layer = ApplicationLayer;
}

impl Target {
    pub fn destination_path(&self) -> &DestinationPath {
        &self.destination_path
    }

    pub fn representation(&self) -> Representation {
        self.representation
    }
}

impl From<(DestinationPath, Representation)> for Target {
    fn from((destination_path, representation): (DestinationPath, Representation)) -> Self {
        Self {
            destination_path,
            representation,
        }
    }
}
