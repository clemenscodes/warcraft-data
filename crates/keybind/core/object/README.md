# keybind_core_object

The object of the game a command card shows: the aggregate of its names, its icons, its texts and
its definition. `Object` in `lib.rs` is an `Entity` and an `AggregateRoot` of
`domain_driven_design_application`, named by its `ObjectIdentity`.

It belongs to the layer of the domain and has the tags `keybind` and `domain`. It declares no port.
Its tests are pure unit tests, run by `cargo nextest run --profile debug -p keybind_core_object`.

## The book

- [The object](docs/object/README.md)
- [The blueprint](docs/blueprint/README.md)
- [The command](docs/command/README.md)
- [The blueprint of a command](docs/command/blueprint/README.md)
- [The definition](docs/definition/README.md)
- [The kind](docs/kind/README.md)
- [The text](docs/text/README.md)
- [The blueprint of the text](docs/text/blueprint/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
