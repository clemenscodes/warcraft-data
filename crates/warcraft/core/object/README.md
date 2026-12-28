# warcraft_core_object

The object of the game: the aggregate of its names, its icons, its texts and its definition.
`Object` in `lib.rs` is an `Entity` and an `AggregateRoot` of `domain_driven_design_application`, named by
its `ObjectIdentity`. The definition of an item and the one of a command are modules of this crate,
because only an object contains them.

It belongs to the layer of the domain and has the tags `warcraft` and `domain`. It declares no port.
Its tests are pure unit tests, run by `cargo nextest run --profile debug -p warcraft_core_object`.

## The book

- [The object](docs/object/README.md)
- [The blueprint](docs/blueprint/README.md)
- [The definition](docs/definition/README.md)
- [The definition of an item](docs/item/README.md)
- [The class of an item](docs/item/class/README.md)
- [The definition of a command](docs/command/README.md)
- [The blueprint of a command](docs/command/blueprint/README.md)
- [The kind](docs/kind/README.md)
- [The text](docs/text/README.md)
- [The blueprint of the text](docs/text/blueprint/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
