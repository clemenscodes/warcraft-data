use super::scope::UnitScope;
use crate::unit::view::UnitView;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use warcraft_core_catalog::Catalog;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_unit::UnitKind;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(super) struct UnitRank<'catalog> {
    priority: u8,
    availability: u32,
    name: &'catalog str,
    identity: ObjectIdentity,
}

impl Layer for UnitRank<'_> {
    type Layer = ApplicationLayer;
}

impl<'catalog> From<(&Catalog, &UnitScope<'_>, UnitView<'catalog>)> for UnitRank<'catalog> {
    fn from((catalog, unit_scope, view): (&Catalog, &UnitScope<'_>, UnitView<'catalog>)) -> Self {
        let identity = view.identity();
        let kind = view.effective_kind();
        let availability = match kind {
            UnitKind::Structure => catalog.maybe_structure_rank(identity).unwrap_or_default(),
            UnitKind::Soldier | UnitKind::Worker | UnitKind::Hero => view.level(),
        };
        Self {
            priority: unit_scope.compute_priority(kind, view.mode()),
            availability,
            name: view.maybe_name().unwrap_or_default(),
            identity,
        }
    }
}
