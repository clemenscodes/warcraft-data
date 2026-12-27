# warcraft_core_combat

The types of attack, defense and weapon, which the combat of a unit and the damage matrix share.
Each is a `ValueObject` of `domain_driven_design_core` made of the spelling in the tables of the
game.

It belongs to the layer of the domain and has the tags `warcraft` and `domain`. It declares no port.
Its tests are pure unit tests, run by `cargo nextest run --profile debug -p warcraft_core_combat`.

## The book

- [The attack type](docs/attack_type/README.md)
- [The defense type](docs/defense_type/README.md)
- [The weapon type](docs/weapon_type/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
