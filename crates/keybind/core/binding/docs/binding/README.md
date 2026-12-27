# The binding

`Binding` is what a file of hotkeys states about one object. It is the binding of an ability, of a
command or of a system hotkey, and `maybe_ability_binding`, `maybe_command_binding` and
`maybe_system_binding` are the binding of each kind. `Binding::from` makes it from a section, whose
kind decides the kind of the binding.

`overlay_base` returns the binding with the values of a base wherever it has none. A system binding
below the overlay of an ability remains as it is. A base of any other kind is replaced.
