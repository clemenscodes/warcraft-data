# warcraft_core_quantity

The quantities the rules of the game compute with. The files of the game write fractions, and each
quantity is a `ValueObject` that counts thousandths instead, so it compares, orders and hashes
exactly. A float is made of a quantity with `f32::from` where a figure is computed.

It belongs to the layer of the domain and has the tags `warcraft` and `domain`. It declares no port.
Its tests are pure unit tests, run by `cargo nextest run --profile debug -p warcraft_core_quantity`.

## The book

- [The armor](docs/armor/README.md)
- [The chance](docs/chance/README.md)
- [The cooldown](docs/cooldown/README.md)
- [The multiplier](docs/multiplier/README.md)
- [The regeneration rate](docs/regeneration_rate/README.md)
- [The growth rate](docs/growth_rate/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
