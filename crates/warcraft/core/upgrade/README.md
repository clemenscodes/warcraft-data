# warcraft_core_upgrade

The definition of an upgrade and the units it swaps. `UpgradeDefinition` in `lib.rs` and `UnitSwap`
are each a `ValueObject` of `domain_driven_design_application`.

It belongs to the layer of the domain and has the tags `warcraft` and `domain`. It declares no port.
Its tests are pure unit tests, run by `cargo nextest run --profile debug -p warcraft_core_upgrade`.

## The book

- [The definition of an upgrade](docs/upgrade/README.md)
- [The swap of a unit](docs/unit_swap/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
