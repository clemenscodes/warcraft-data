# warcraft_core_balance

The constants of the gameplay and the damage matrix. `GameplayConstants` in `lib.rs` is a
`ValueObject` of `domain_driven_design_application` that a program reads out of the files of the game and
passes to whatever computes with it.

It belongs to the layer of the domain and has the tags `warcraft` and `domain`. It declares no port.
Its tests are pure unit tests, run by `cargo nextest run --profile debug -p warcraft_core_balance`.

## The book

- [The constants of the gameplay](docs/gameplay_constants/README.md)
- [The blueprint](docs/blueprint/README.md)
- [The bonuses](docs/bonus/README.md)
- [The bonuses of strength](docs/bonus/strength/README.md)
- [The bonuses of intelligence](docs/bonus/intelligence/README.md)
- [The bonuses of agility](docs/bonus/agility/README.md)
- [The effectiveness of a damage](docs/effectiveness/README.md)
- [The damage matrix](docs/matrix/README.md)
- [The blueprint of the damage matrix](docs/matrix/blueprint/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
