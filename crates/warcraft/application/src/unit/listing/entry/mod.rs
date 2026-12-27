use crate::unit::view::UnitView;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::read_model::ReadModel;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_unit::UnitKind;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct UnitEntry {
    identity: ObjectIdentity,
    kind: UnitKind,
}

impl Layer for UnitEntry {
    type Layer = ApplicationLayer;
}

impl ReadModel for UnitEntry {}

impl From<UnitView<'_>> for UnitEntry {
    fn from(view: UnitView<'_>) -> Self {
        let identity = view.identity();
        let kind = view.effective_kind();
        Self { identity, kind }
    }
}

impl UnitEntry {
    pub fn identity(&self) -> ObjectIdentity {
        self.identity
    }

    pub fn kind(&self) -> UnitKind {
        self.kind
    }
}
