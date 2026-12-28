mod class;
mod definition;
mod view;

use crate::catalog::Catalog;
use crate::identity::ObjectIdentity;
use crate::object::Object;
use crate::unit::{UnitView, Units};
pub use class::AbilityClass;
pub use definition::AbilityDefinition;
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
pub use view::AbilityView;

pub const MAXIMUM_ABILITY_LEVEL: usize = warcraft_core_ability::MAXIMUM_ABILITY_LEVEL;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Abilities {
    catalog: Catalog,
}

impl Layer for Abilities {
    type Layer = ApplicationLayer;
}

impl ApplicationService for Abilities {}

impl From<Catalog> for Abilities {
    fn from(catalog: Catalog) -> Self {
        Self { catalog }
    }
}

impl Abilities {
    pub fn maybe_ability(&self, ability: ObjectIdentity) -> Option<AbilityView<'_>> {
        let object = self.catalog.maybe_object(ability);
        object.and_then(Self::maybe_view)
    }

    pub fn list_abilities(&self) -> impl Iterator<Item = AbilityView<'_>> {
        self.catalog.objects().filter_map(Self::maybe_view)
    }

    pub fn list_units(&self, ability: ObjectIdentity) -> impl Iterator<Item = UnitView<'_>> {
        let units = self.catalog.ability_units(ability);
        let objects = units.filter_map(|unit| self.catalog.maybe_object(unit));
        objects.filter_map(Units::maybe_view)
    }

    pub fn list_counterparts(
        &self,
        ability: ObjectIdentity,
    ) -> impl Iterator<Item = AbilityView<'_>> {
        let counterparts = self.catalog.ability_counterparts(ability);
        counterparts.filter_map(|counterpart| self.maybe_ability(counterpart))
    }

    pub(crate) fn maybe_view(object: Object<'_>) -> Option<AbilityView<'_>> {
        let definition = object.definition().maybe_ability();
        definition.map(|definition| AbilityView::from((object, definition)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::tests::fixture::catalog_factory;

    mod helper {
        use super::*;

        pub(super) fn list_counterparts(ability: &'static str) -> Vec<ObjectIdentity> {
            let abilities = Abilities::from(catalog_factory());
            let counterparts = abilities.list_counterparts(ObjectIdentity::new(ability));
            counterparts
                .map(|counterpart| counterpart.identity())
                .collect()
        }
    }

    #[test]
    fn an_ability_is_read_by_its_identity_and_a_unit_is_none() {
        let abilities = Abilities::from(catalog_factory());

        let ability = abilities.maybe_ability(ObjectIdentity::new("AHtb"));

        let ability = ability.unwrap();
        assert_eq!(ability.identity(), ObjectIdentity::new("AHtb"));
        assert_eq!(ability.maybe_name(), Some("Storm Bolt"));
        assert_eq!(
            ability.maybe_icon(),
            ability.icons().first().map(String::as_str)
        );
        assert_eq!(ability.maybe_code(), Some(ObjectIdentity::new("AHtb")));
        assert_eq!(abilities.maybe_ability(ObjectIdentity::new("hpea")), None);
        assert_eq!(abilities.maybe_ability(ObjectIdentity::new("none")), None);
    }

    #[test]
    fn the_list_of_the_abilities_contains_no_object_of_another_kind() {
        let catalog = catalog_factory();
        let abilities = Abilities::from(catalog.clone());

        let ability_count = abilities.list_abilities().count();

        let objects = catalog.objects();
        let expectation = objects.filter(|object| object.definition().maybe_ability().is_some());
        assert_eq!(ability_count, expectation.count());
    }

    #[test]
    fn every_unit_an_ability_lists_has_that_ability() {
        let catalog = catalog_factory();
        let abilities = Abilities::from(catalog.clone());
        let units = Units::from(catalog);
        let ability = ObjectIdentity::new("AHhb");
        let worker_ability = ObjectIdentity::new("Ahrp");

        let ability_units = abilities.list_units(ability);
        let workers = abilities.list_units(worker_ability);

        let ability_units: Vec<ObjectIdentity> = ability_units
            .map(|unit| unit.identity())
            .collect();
        let workers: Vec<ObjectIdentity> = workers.map(|unit| unit.identity()).collect();
        assert!(ability_units.contains(&ObjectIdentity::new("Hpal")));
        assert!(workers.contains(&ObjectIdentity::new("hpea")));
        assert!(ability_units.iter().all(|unit| {
            let mut unit_abilities = units.list_abilities(*unit);
            unit_abilities.any(|view| view.identity() == ability)
        }));
    }

    #[test]
    fn the_ability_of_a_variant_lists_its_counterpart() {
        let ability_counterparts = helper::list_counterparts("Abu3");

        let counterpart_abilities = helper::list_counterparts("Abu2");

        assert_eq!(ability_counterparts, [ObjectIdentity::new("Abu2")]);
        assert_eq!(counterpart_abilities, [ObjectIdentity::new("Abu3")]);
    }

    #[test]
    fn an_ability_lists_every_counterpart() {
        let abilities = ["Asdg", "Asd2"];

        let [ability_counterparts, counterpart_abilities] = abilities
            .map(helper::list_counterparts);

        assert!(ability_counterparts.contains(&ObjectIdentity::new("Asd2")));
        assert!(ability_counterparts.contains(&ObjectIdentity::new("Asd3")));
        assert!(counterpart_abilities.contains(&ObjectIdentity::new("Asdg")));
    }

    #[test]
    fn an_ability_every_tier_shares_has_no_counterpart() {
        let counterparts = helper::list_counterparts("AHhb");

        assert_eq!(counterparts, []);
    }
}
