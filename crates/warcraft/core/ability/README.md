# warcraft_core_ability

The definition of an ability and the variants its talents make. `AbilityDefinition` in `lib.rs`,
`OffState`, `AbilityClass` and `TalentVariant` are each a `ValueObject` of
`domain_driven_design_core`.

It belongs to the layer of the domain and has the tags `warcraft` and `domain`. It declares no port.
Its tests are pure unit tests, run by `cargo nextest run --profile debug -p warcraft_core_ability`.

## The book

- [The definition of an ability](docs/ability/README.md)
- [The blueprint](docs/blueprint/README.md)
- [The class of an ability](docs/class/README.md)
- [The error of a level](docs/error/README.md)
- [The off state](docs/off_state/README.md)
- [The blueprint of the off state](docs/off_state/blueprint/README.md)
- [The variant of a talent](docs/talent_variant/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
