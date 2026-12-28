use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Carriers {
    identities: Vec<ObjectIdentity>,
}

impl Layer for Carriers {
    type Layer = ApplicationLayer;
}

impl ReadModel for Carriers {}

impl From<&keybind_core_conflict::graph::Carriers> for Carriers {
    fn from(carriers: &keybind_core_conflict::graph::Carriers) -> Self {
        Self {
            identities: carriers
                .identities()
                .iter()
                .copied()
                .map(ObjectIdentity::from)
                .collect(),
        }
    }
}

impl Carriers {
    pub fn identities(&self) -> &[ObjectIdentity] {
        &self.identities
    }

    pub fn count(&self) -> usize {
        self.identities.len()
    }
}
