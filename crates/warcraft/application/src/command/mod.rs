mod definition;
mod view;

use crate::catalog::Catalog;
use crate::identity::ObjectIdentity;
use crate::object::Object;
pub use definition::CommandDefinition;
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
pub use view::CommandView;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Commands {
    catalog: Catalog,
}

impl Layer for Commands {
    type Layer = ApplicationLayer;
}

impl ApplicationService for Commands {}

impl From<Catalog> for Commands {
    fn from(catalog: Catalog) -> Self {
        Self { catalog }
    }
}

impl Commands {
    pub fn maybe_command(&self, command: ObjectIdentity) -> Option<CommandView<'_>> {
        let object = self.catalog.maybe_object(command);
        object.and_then(Self::maybe_view)
    }

    pub fn list_commands(&self) -> impl Iterator<Item = CommandView<'_>> {
        self.catalog.objects().filter_map(Self::maybe_view)
    }

    pub(crate) fn maybe_view(object: Object<'_>) -> Option<CommandView<'_>> {
        let definition = object.definition().maybe_command();
        definition.map(|definition| CommandView::from((object, definition)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::tests::fixture::catalog_factory;

    #[test]
    fn a_command_is_read_by_its_identity_and_a_unit_is_none() {
        let catalog = catalog_factory();
        let commands = Commands::from(catalog.clone());
        let identity = ObjectIdentity::new("CmdMove");

        let command = commands.maybe_command(identity);

        let command = command.unwrap();
        let object = catalog.maybe_object(identity).unwrap();
        let definition = object.definition().maybe_command().unwrap();
        let position = definition.maybe_default_button_position();
        assert_eq!(command.identity(), identity);
        assert_eq!(
            command.maybe_name(),
            object.names().first().map(String::as_str)
        );
        assert_eq!(command.maybe_tip(), definition.maybe_tip());
        assert_eq!(command.maybe_default_button_position(), position);
        assert_eq!(commands.maybe_command(ObjectIdentity::new("hpea")), None);
    }

    #[test]
    fn the_list_of_the_commands_contains_no_object_of_another_kind() {
        let catalog = catalog_factory();
        let commands = Commands::from(catalog.clone());

        let command_count = commands.list_commands().count();

        let objects = catalog.objects();
        let expectation = objects.filter(|object| object.definition().maybe_command().is_some());
        assert_eq!(command_count, expectation.count());
    }
}
