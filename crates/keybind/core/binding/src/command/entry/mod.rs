use crate::command::CommandBinding;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct CommandEntry<'binding> {
    command_identity: ObjectIdentity,
    command_binding: &'binding CommandBinding,
}

impl Layer for CommandEntry<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for CommandEntry<'_> {}

impl<'binding> CommandEntry<'binding> {
    pub fn command_identity(&self) -> ObjectIdentity {
        self.command_identity
    }

    pub fn command_binding(&self) -> &'binding CommandBinding {
        self.command_binding
    }
}

impl<'binding> From<(ObjectIdentity, &'binding CommandBinding)> for CommandEntry<'binding> {
    fn from(
        (command_identity, command_binding): (ObjectIdentity, &'binding CommandBinding),
    ) -> Self {
        Self {
            command_identity,
            command_binding,
        }
    }
}
