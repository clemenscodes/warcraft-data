use super::entry::UnitEntry;
use crate::unit::UnitKind;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct UnitGroup {
    kind: UnitKind,
    entries: Vec<UnitEntry>,
}

impl Layer for UnitGroup {
    type Layer = ApplicationLayer;
}

impl ReadModel for UnitGroup {}

impl From<(UnitKind, &[UnitEntry])> for UnitGroup {
    fn from((kind, entries): (UnitKind, &[UnitEntry])) -> Self {
        let group_entries = entries.iter().filter(|entry| entry.kind() == kind);
        let entries = group_entries.copied().collect();
        Self { kind, entries }
    }
}

impl UnitGroup {
    pub fn kind(&self) -> UnitKind {
        self.kind
    }

    pub fn entries(&self) -> &[UnitEntry] {
        &self.entries
    }
}
