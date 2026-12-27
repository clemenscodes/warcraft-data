# extraction_core_aggregation

The composition of every parsed file into the records of the catalog.

`Aggregation::from(game_data)` contains what the rules read from the files of the game, and
`CatalogRecord::try_from(aggregation)` is the complete catalog. Both are pure values, so the same game data
yields the same catalog. Game data without a unit, an item, an ability or a constant of the gameplay yields
no catalog but an `AggregationError`.

A module exists for each kind of object: units, abilities, upgrades, items and commands. Each one turns the
game data into `ObjectRecords`, and the aggregation adds them in this order. Where two kinds have the same
identity, the later one wins. The texts, the icons and the cells every kind reads have modules of their own.

It belongs to the layer of the domain and has the tags `extraction` and `domain`. It declares no port and
performs no input or output: the game data comes from `extraction_core_rule`, and the records belong to
`extraction_core_record`. Its tests are pure unit tests over small files, run by
`cargo nextest run --profile debug -p extraction_core_aggregation`.

## The book

- [The source of an object](docs/source/README.md)
- [The texts](docs/text/README.md)
- [The path of an icon](docs/icon_path/README.md)
- [The draft of an object](docs/object/README.md)
- [The units](docs/unit/README.md)
- [The abilities of a race for items](docs/racial_ability/README.md)
- [The abilities](docs/ability/README.md)
- [The items](docs/item/README.md)
- [The upgrades](docs/upgrade/README.md)
- [The commands](docs/command/README.md)
- [The talents](docs/talent/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
