# warcraft_core_race

The races of the game. `Race` in `lib.rs` is a `ValueObject` of `domain_driven_design_application`.

It belongs to the layer of the domain and has the tags `warcraft` and `domain`. It declares no port.
Its tests are pure unit tests, run by `cargo nextest run --profile debug -p warcraft_core_race`.

## The book

- [The race](docs/race/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
