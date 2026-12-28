# warcraft_core_grid

The coordinates of the buttons on a command card, whose grid has four columns and three rows.
`Coordinate` in `lib.rs` consists of a `Column` and a `Row`, and each of them is a `ValueObject` of
`domain_driven_design_application`.

It belongs to the layer of the domain and has the tags `warcraft` and `domain`. It declares no port.
Its tests are pure unit tests, run by `cargo nextest run --profile debug -p warcraft_core_grid`.

## The book

- [The coordinate](docs/coordinate/README.md)
- [The column](docs/column/README.md)
- [The error of a column](docs/column/error/README.md)
- [The row](docs/row/README.md)
- [The error of a row](docs/row/error/README.md)
- [The error of a coordinate](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
