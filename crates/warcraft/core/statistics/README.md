# warcraft_core_statistics

The statistics of a unit, computed from its combat, its attributes and the constants of the
gameplay. `UnitStatistics` in `lib.rs` belongs to the layer of the domain. A figure is a float,
which has no exact equality, so no type with one is a `ValueObject`.

It belongs to the layer of the domain and has the tags `warcraft` and `domain`. It declares no port.
Its tests are pure unit tests, run by `cargo nextest run --profile debug -p
warcraft_core_statistics`.

## The book

- [The statistics of a unit](docs/statistics/README.md)
- [The blueprint](docs/blueprint/README.md)
- [The armor](docs/armor/README.md)
- [The attack](docs/attack/README.md)
- [The range of an attack](docs/attack/range/README.md)
- [The speed of an attack](docs/attack/speed/README.md)
- [The figure of a count](docs/count_figure/README.md)
- [The damage](docs/damage/README.md)
- [The range of a damage](docs/damage/range/README.md)
- [The rate of a damage](docs/damage/rate/README.md)
- [The effective hit points](docs/effective_hit_points/README.md)
- [The evasion](docs/evasion/README.md)
- [The floor of a figure](docs/floor_count/README.md)
- [The gain](docs/gain/README.md)
- [The statistics of a hero](docs/hero/README.md)
- [The statistic of an attribute](docs/hero/attribute/README.md)
- [The bonuses of a hero](docs/hero/bonuses/README.md)
- [The hit points](docs/hit_points/README.md)
- [The mana](docs/mana/README.md)
- [The matchup](docs/matchup/README.md)
- [The strength of a matchup](docs/matchup/strength/README.md)
- [The regeneration](docs/regeneration/README.md)
- [The regeneration of hit points](docs/regeneration/hit_point/README.md)
- [The regeneration of mana](docs/regeneration/mana/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
