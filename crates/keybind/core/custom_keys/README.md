# keybind_core_custom_keys

The file `CustomKeys.txt`, from which the game reads the hotkeys of a player. `CustomKeys` in `lib.rs`
is an `Entity` and an `AggregateRoot` of `domain_driven_design_application` with the `CustomKeysIdentity`, and
contains the binding of each object. It is parsed from a text with a `Catalog` and reads as that text.

It belongs to the layer of the domain and has the tags `keybind` and `domain`. It declares no port.
Its tests are pure unit tests over the catalog of the feature `fixture` of `keybind_core_catalog`, run
by `cargo nextest run --profile debug -p keybind_core_custom_keys`.

## The book

- [The file](docs/custom_keys/README.md)
- [The identity](docs/identity/README.md)
- [The parser](docs/parser/README.md)
- [The layout of a file](docs/layout/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
