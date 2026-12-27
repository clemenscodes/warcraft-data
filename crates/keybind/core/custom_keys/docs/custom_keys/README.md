# The file

`CustomKeys` contains a binding for each object, in the order of the identities. It reads as the text of
the file, with a section for each binding.

## Queries

`maybe_binding` is the binding of an object, and `maybe_ability_binding`, `maybe_command_binding` and
`maybe_system_binding` are the binding of a single kind. `binding_entries`, `ability_entries` and
`command_entries` iterate over the bindings with their objects. `maybe_position` is the position of a
slot in the context of a card, and `maybe_slot` the first of several slots at a coordinate.

`maybe_token` is the token that activates a slot: the first token of its hotkey, or the letter of its
cell in a layout where the binding has no hotkey. A slot without a position has no token.

## Changes

Every change consumes the file and returns the new one. It moves the binding of the object out of the
map and back, so a change copies neither the map nor a binding.

- `insert_binding` replaces the binding of an object.
- `change_ability` and `change_command` pass the binding to a function that returns the new one. An
  object without a binding of that kind starts with the default one.
- `set_system_hotkey` sets the key of a system hotkey, and `swap_system_hotkeys` exchanges two keys. A
  section that the file does not have remains absent, and the other one receives the code 0.
- `overlay_base` returns a base with the values of this file above it.

An identity compares in any case, and a change leaves the header of a section as it is. A change of many
bindings iterates over the file and collects a new one, since `CustomKeys` is an `IntoIterator` and a
`FromIterator` of the same entries.
