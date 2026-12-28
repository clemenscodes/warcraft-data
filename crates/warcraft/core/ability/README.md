# warcraft_core_ability

The definition of an ability. `AbilityDefinition` in `lib.rs` and `AbilityClass` are each a
`ValueObject` of `domain_driven_design_application`.

It belongs to the layer of the domain and has the tags `warcraft` and `domain`. It declares no port.
Its tests are pure unit tests, run by `cargo nextest run --profile debug -p warcraft_core_ability`.

## The book

- [The definition of an ability](docs/ability/README.md)
- [The blueprint](docs/blueprint/README.md)
- [The class of an ability](docs/class/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
