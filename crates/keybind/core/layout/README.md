# keybind_core_layout

The letters of the grid of a command card. `GridLayout` in `lib.rs` is an `Entity` and an
`AggregateRoot` of `domain_driven_design_application` with the `GridLayoutIdentity`, and has a letter for each
cell of the grid.

It belongs to the layer of the domain and has the tags `keybind` and `domain`. It declares no port.
Its tests are pure unit tests, run by `cargo nextest run --profile debug -p keybind_core_layout`.

## The book

- [The layout](docs/layout/README.md)
- [The identity](docs/identity/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
