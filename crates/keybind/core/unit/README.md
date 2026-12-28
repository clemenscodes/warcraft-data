# keybind_core_unit

What a command card reads of a unit: its kind, its commands, its abilities, and what it builds,
trains, researches and sells. `UnitDefinition` in `lib.rs` is a `ValueObject` of
`domain_driven_design_application`, and so is every part of it.

It belongs to the layer of the domain and has the tags `keybind` and `domain`. It declares no port.
Its tests are pure unit tests, run by `cargo nextest run --profile debug -p keybind_core_unit`.

## The book

- [The definition of a unit](docs/unit/README.md)
- [The blueprint](docs/blueprint/README.md)
- [The kind](docs/kind/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
