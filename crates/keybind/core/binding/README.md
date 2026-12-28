# keybind_core_binding

The bindings of the objects in a file of hotkeys. `Binding` in `lib.rs` is a `ValueObject` of
`domain_driven_design_application`: the `AbilityBinding` of an ability, the `CommandBinding` of a command or
the `SystemBinding` of a system hotkey. A `Section` is what a file states about one object, and makes
the binding of its kind. Every binding reads as the lines of its section.

It belongs to the layer of the domain and has the tags `keybind` and `domain`. It declares no port.
Its tests are pure unit tests, run by `cargo nextest run --profile debug -p keybind_core_binding`.

## The book

- [The binding](docs/binding/README.md)
- [The binding of an ability](docs/ability/README.md)
- [The binding of a command](docs/command/README.md)
- [The binding of a system hotkey](docs/system/README.md)
- [The entry](docs/entry/README.md)
- [The section](docs/section/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
