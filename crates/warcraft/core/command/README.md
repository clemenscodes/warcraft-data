# warcraft_core_command

The definition of a command and its label. `CommandDefinition` in `lib.rs` and `CommandLabel` are
each a `ValueObject` of `domain_driven_design_core`.

It belongs to the layer of the domain and has the tags `warcraft` and `domain`. It declares no port.
Its tests are pure unit tests, run by `cargo nextest run --profile debug -p warcraft_core_command`.

## The book

- [The definition of a command](docs/command/README.md)
- [The blueprint](docs/blueprint/README.md)
- [The label](docs/label/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
