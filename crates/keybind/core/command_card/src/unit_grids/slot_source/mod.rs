use super::card_draft::CardSlot;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use keybind_core_hotkey::AbilityIdentity;
use keybind_core_slot::SlotIdentity;
use warcraft_core_catalog::Catalog;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_object::Object;
use warcraft_core_unit::UnitDefinition;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct SlotSource<'catalog> {
    catalog: &'catalog Catalog,
    unit_identity: ObjectIdentity,
    definition: &'catalog UnitDefinition,
}

impl Layer for SlotSource<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for SlotSource<'_> {}

impl<'catalog> From<(&'catalog Catalog, ObjectIdentity, &'catalog UnitDefinition)>
    for SlotSource<'catalog>
{
    fn from(
        (catalog, unit_identity, definition): (
            &'catalog Catalog,
            ObjectIdentity,
            &'catalog UnitDefinition,
        ),
    ) -> Self {
        Self {
            catalog,
            unit_identity,
            definition,
        }
    }
}

impl<'catalog> SlotSource<'catalog> {
    pub(crate) fn catalog(&self) -> &'catalog Catalog {
        self.catalog
    }

    pub(crate) fn unit_identity(&self) -> ObjectIdentity {
        self.unit_identity
    }

    pub(crate) fn definition(&self) -> &'catalog UnitDefinition {
        self.definition
    }

    pub(crate) fn maybe_visible_object(
        &self,
        identity: ObjectIdentity,
    ) -> Option<&'catalog Object> {
        let object = self.catalog.maybe_object(identity)?;
        object.has_visible_icon().then_some(object)
    }

    pub(crate) fn maybe_ability_slot(&self, identity: ObjectIdentity) -> Option<CardSlot> {
        let object = self.maybe_visible_object(identity)?;
        let ability_identity = AbilityIdentity::from(identity);
        let slot_identity = SlotIdentity::Ability { ability_identity };
        let coordinate = object.maybe_default_button_position();
        Some(CardSlot::from((slot_identity, coordinate)))
    }

    pub(crate) fn maybe_research_slot(&self, identity: ObjectIdentity) -> Option<CardSlot> {
        let object = self.maybe_visible_object(identity)?;
        let ability_identity = AbilityIdentity::from(identity);
        let slot_identity = SlotIdentity::Ability { ability_identity };
        let coordinate = object.maybe_default_research_button_position();
        Some(CardSlot::from((slot_identity, coordinate)))
    }

    pub(crate) fn maybe_command_slot(&self, command_identity: ObjectIdentity) -> Option<CardSlot> {
        let object = self.maybe_visible_object(command_identity)?;
        let slot_identity = SlotIdentity::Command { command_identity };
        let coordinate = object.maybe_default_button_position();
        Some(CardSlot::from((slot_identity, coordinate)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use warcraft_core_catalog::tests::fixture::catalog_factory;

    #[test]
    fn an_object_without_a_visible_icon_has_no_slot() {
        let catalog = catalog_factory();
        let definition = UnitDefinition::default();
        let unit_identity = ObjectIdentity::new("hfoo");
        let slot_source = SlotSource::from((&catalog, unit_identity, &definition));
        let ability = ObjectIdentity::new("Aall");

        let card_slots = [
            slot_source.maybe_ability_slot(ability),
            slot_source.maybe_research_slot(ability),
            slot_source.maybe_command_slot(ability),
        ];

        assert_eq!(card_slots, [None, None, None]);
    }

    #[test]
    fn an_object_with_a_visible_icon_has_the_slot_of_its_position() {
        let catalog = catalog_factory();
        let definition = UnitDefinition::default();
        let unit_identity = ObjectIdentity::new("Hpal");
        let slot_source = SlotSource::from((&catalog, unit_identity, &definition));
        let ability = ObjectIdentity::new("AHhb");
        let stop_command = ObjectIdentity::new("CmdStop");

        let card_slots = [
            slot_source.maybe_ability_slot(ability),
            slot_source.maybe_research_slot(ability),
            slot_source.maybe_command_slot(stop_command),
        ];

        let ability_identity = AbilityIdentity::from(ability);
        let ability_slot = SlotIdentity::Ability { ability_identity };
        let command_slot = SlotIdentity::Command {
            command_identity: stop_command,
        };
        let ability_object = catalog.maybe_object(ability).unwrap();
        let command_object = catalog.maybe_object(stop_command).unwrap();
        let button_position = ability_object.maybe_default_button_position();
        let research_position = ability_object.maybe_default_research_button_position();
        let command_position = command_object.maybe_default_button_position();
        let expectation = [
            (ability_slot, button_position),
            (ability_slot, research_position),
            (command_slot, command_position),
        ];
        assert_eq!(card_slots, expectation.map(CardSlot::from).map(Some));
    }
}
