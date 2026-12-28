use crate::Binding;
use crate::ability::AbilityEntry;
use crate::command::CommandEntry;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_hotkey::AbilityIdentity;
use keybind_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct BindingEntry<'binding> {
    object_identity: ObjectIdentity,
    binding: &'binding Binding,
}

impl Layer for BindingEntry<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for BindingEntry<'_> {}

impl<'binding> BindingEntry<'binding> {
    pub fn object_identity(&self) -> ObjectIdentity {
        self.object_identity
    }

    pub fn binding(&self) -> &'binding Binding {
        self.binding
    }

    pub fn maybe_ability_entry(&self) -> Option<AbilityEntry<'binding>> {
        let ability_identity = AbilityIdentity::from(self.object_identity);
        self.binding
            .maybe_ability_binding()
            .map(|ability_binding| AbilityEntry::from((ability_identity, ability_binding)))
    }

    pub fn maybe_command_entry(&self) -> Option<CommandEntry<'binding>> {
        self.binding
            .maybe_command_binding()
            .map(|command_binding| CommandEntry::from((self.object_identity, command_binding)))
    }
}

impl<'binding> From<(ObjectIdentity, &'binding Binding)> for BindingEntry<'binding> {
    fn from((object_identity, binding): (ObjectIdentity, &'binding Binding)) -> Self {
        Self {
            object_identity,
            binding,
        }
    }
}

impl fmt::Display for BindingEntry<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            object_identity,
            binding,
        } = self;
        writeln!(formatter, "[{object_identity}]\n{binding}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ability::AbilityBinding;
    use crate::command::CommandBinding;
    use alloc::string::String;
    use alloc::string::ToString;

    #[test]
    fn an_entry_reads_as_its_section() {
        let command_binding = CommandBinding::default().set_tip(Some(String::from("Move")));
        let binding = Binding::from(command_binding);
        let object_identity = ObjectIdentity::new("CmdMove");

        let binding_entry = BindingEntry::from((object_identity, &binding));

        assert_eq!(binding_entry.to_string(), "[CmdMove]\nTip=Move\n\n");
        assert_eq!(binding_entry.object_identity(), object_identity);
        assert_eq!(binding_entry.binding(), &binding);
    }

    #[test]
    fn the_binding_of_an_ability_makes_the_entry_of_an_ability() {
        let ability_binding = AbilityBinding::default();
        let binding = Binding::from(ability_binding.clone());
        let object_identity = ObjectIdentity::new("AHhb");
        let binding_entry = BindingEntry::from((object_identity, &binding));

        let ability_entry = binding_entry.maybe_ability_entry().unwrap();

        let ability_identity = AbilityIdentity::from(object_identity);
        assert_eq!(ability_entry.ability_identity(), ability_identity);
        assert_eq!(ability_entry.ability_binding(), &ability_binding);
        assert_eq!(binding_entry.maybe_command_entry(), None);
    }

    #[test]
    fn the_binding_of_a_command_makes_the_entry_of_a_command() {
        let command_binding = CommandBinding::default();
        let binding = Binding::from(command_binding.clone());
        let object_identity = ObjectIdentity::new("CmdMove");
        let binding_entry = BindingEntry::from((object_identity, &binding));

        let command_entry = binding_entry.maybe_command_entry().unwrap();

        assert_eq!(command_entry.command_identity(), object_identity);
        assert_eq!(command_entry.command_binding(), &command_binding);
        assert_eq!(binding_entry.maybe_ability_entry(), None);
    }
}
