# warcraft_core_item

The definition of an item and its class. `ItemDefinition` in `lib.rs` is a `ValueObject` of
`domain_driven_design_core`.

It belongs to the layer of the domain and has the tags `warcraft` and `domain`. It declares no port.
Its tests are pure unit tests, run by `cargo nextest run --profile debug -p warcraft_core_item`.

## The book

- [The definition of an item](docs/item/README.md)
- [The class of an item](docs/class/README.md)
- [The error of a class](docs/class/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
