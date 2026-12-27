# warcraft_core_unit

The definition of a unit: its kind, its combat, what it builds, trains and sells, and the attributes
of a hero. `UnitDefinition` in `lib.rs` is a `ValueObject` of `domain_driven_design_core`, and so is
every part of it. `StructureAttack` is a `Specification`.

It belongs to the layer of the domain and has the tags `warcraft` and `domain`. It declares no port.
Its tests are pure unit tests, run by `cargo nextest run --profile debug -p warcraft_core_unit`.

## The book

- [The definition of a unit](docs/unit/README.md)
- [The blueprint](docs/blueprint/README.md)
- [The attack](docs/attack/README.md)
- [The blueprint of an attack](docs/attack/blueprint/README.md)
- [The attack of a building](docs/structure_attack/README.md)
- [The combat](docs/combat/README.md)
- [The blueprint of a combat](docs/combat/blueprint/README.md)
- [The editor](docs/editor/README.md)
- [The presence in the editor](docs/editor/presence/README.md)
- [The visibility in the editor](docs/editor/visibility/README.md)
- [The attributes of a hero](docs/hero/README.md)
- [The base of the attributes](docs/hero/base/README.md)
- [The growth of the attributes](docs/hero/growth/README.md)
- [The primary attribute](docs/primary_attribute/README.md)
- [The error of a primary attribute](docs/primary_attribute/error/README.md)
- [The kind](docs/kind/README.md)
- [The mana pool](docs/mana_pool/README.md)
- [The mode](docs/mode/README.md)
- [The error of a mode](docs/mode/error/README.md)
- [The type of a regeneration](docs/regeneration_type/README.md)
- [The specialty](docs/specialty/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
