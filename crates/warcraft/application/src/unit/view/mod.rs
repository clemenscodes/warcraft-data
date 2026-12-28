use crate::identity::ObjectIdentity;
use crate::object::Object;
use crate::race::Race;
use crate::unit::{UnitDefinition, UnitKind, UnitMode};
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
use domain_driven_design_application::specification::{CandidateDecision, Specification};
use warcraft_core_unit::StructureAttack;

const DEFAULT_NAME: &str = "(unnamed)";

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct UnitView<'catalog> {
    object: Object<'catalog>,
    definition: UnitDefinition<'catalog>,
}

impl Layer for UnitView<'_> {
    type Layer = ApplicationLayer;
}

impl ReadModel for UnitView<'_> {}

impl<'catalog> From<(Object<'catalog>, UnitDefinition<'catalog>)> for UnitView<'catalog> {
    fn from((object, definition): (Object<'catalog>, UnitDefinition<'catalog>)) -> Self {
        Self { object, definition }
    }
}

impl<'catalog> UnitView<'catalog> {
    pub fn identity(&self) -> ObjectIdentity {
        self.object.identity()
    }

    pub fn maybe_name(&self) -> Option<&'catalog str> {
        self.object.names().first().map(String::as_str)
    }

    pub fn display_name(&self) -> &'catalog str {
        self.maybe_name().unwrap_or(DEFAULT_NAME)
    }

    pub fn names(&self) -> &'catalog [String] {
        self.object.names()
    }

    pub fn maybe_race(&self) -> Option<Race> {
        self.object.maybe_race()
    }

    pub fn kind(&self) -> UnitKind {
        self.definition.kind()
    }

    pub fn effective_kind(&self) -> UnitKind {
        self.definition.resolve_effective_kind()
    }

    pub fn mode(&self) -> UnitMode {
        self.definition.mode()
    }

    pub fn level(&self) -> u32 {
        self.definition.level()
    }

    pub fn maybe_icon(&self) -> Option<&'catalog str> {
        self.object.icons().first().map(String::as_str)
    }

    pub fn icons(&self) -> &'catalog [String] {
        self.object.icons()
    }

    pub fn maybe_ubertip(&self) -> Option<&'catalog str> {
        self.object.maybe_ubertip()
    }

    pub fn abilities(&self) -> impl Iterator<Item = ObjectIdentity> + use<'catalog> {
        self.definition.abilities()
    }

    pub fn hero_abilities(&self) -> impl Iterator<Item = ObjectIdentity> + use<'catalog> {
        self.definition.hero_abilities()
    }

    pub fn has_structure_attack(&self) -> bool {
        let identity = warcraft_core_identity::ObjectIdentity::from(self.identity());
        let candidate_decision = StructureAttack.decide_acceptance(&identity);
        candidate_decision == CandidateDecision::Acceptance
    }

    pub(crate) fn definition(&self) -> UnitDefinition<'catalog> {
        self.definition
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::tests::fixture::catalog_factory;

    #[test]
    fn a_view_reads_the_object_of_its_unit() {
        let catalog = catalog_factory();
        let identity = ObjectIdentity::new("hpea");
        let object = catalog.maybe_object(identity).unwrap();
        let definition = catalog.maybe_unit(identity).unwrap();

        let view = UnitView::from((object, definition));

        assert_eq!(view.identity(), identity);
        assert_eq!(view.maybe_name(), Some("Peasant"));
        assert_eq!(view.display_name(), "Peasant");
        assert_eq!(view.names(), ["Peasant"]);
        assert_eq!(view.maybe_race(), Some(Race::Human));
        assert_eq!(view.kind(), UnitKind::Worker);
        assert_eq!(view.effective_kind(), UnitKind::Worker);
        assert_eq!(view.mode(), UnitMode::Melee);
        assert_eq!(view.level(), 1);
        assert_eq!(view.maybe_icon(), Some("commandbuttons/btnpeasant.blp"));
        assert_eq!(view.icons(), ["commandbuttons/btnpeasant.blp"]);
        assert_eq!(view.maybe_ubertip(), object.maybe_ubertip());
        assert!(view.abilities().eq(definition.abilities()));
        assert_eq!(view.hero_abilities().count(), 0);
    }

    #[test]
    fn a_unit_without_a_name_has_the_default_name_as_its_display_name() {
        let core_object = warcraft_core_object::Object::default();
        let object = Object::from(&core_object);
        let definition = object.definition().maybe_unit().unwrap();

        let view = UnitView::from((object, definition));

        assert_eq!(view.maybe_name(), None);
        assert_eq!(view.display_name(), "(unnamed)");
    }

    #[test]
    fn a_structure_of_the_attack_list_has_an_attack_and_its_counterpart_has_none() {
        let catalog = catalog_factory();
        let [structure, counterpart] = ["hgtw", "htow"].map(|text| {
            let object = catalog.maybe_object(ObjectIdentity::new(text)).unwrap();
            let definition = object.definition().maybe_unit().unwrap();
            UnitView::from((object, definition))
        });

        let has_structure_attack = structure.has_structure_attack();

        assert!(has_structure_attack);
        assert!(!counterpart.has_structure_attack());
    }
}
