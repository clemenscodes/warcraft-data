use super::entry::UnitEntry;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::read_model::ReadModel;
use warcraft_core_unit::UnitKind;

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
