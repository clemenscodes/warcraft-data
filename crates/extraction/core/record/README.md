# extraction_core_record

The records of the objects an archive yields, before they are a catalog.

Every value a record contains is a type of this crate: the identity, the coordinate, the race, the
quantities, the hotkeys and the constants of the gameplay. A rule parses such a value from the text of
a file, and the aggregation composes the records from them. The family names no crate of another one,
and the values are only as wide as the rules and the aggregation need.

A record has public fields, and whoever parses fills it. `CatalogRecord` is the whole of them, the
result of the aggregation.

It belongs to the layer of the domain and has the tags `extraction` and `domain`. It declares no
port. Its tests are pure unit tests, run by
`cargo nextest run --profile debug -p extraction_core_record`.

## The book

- [The record of the catalog](docs/catalog/README.md)
- [The objects](docs/objects/README.md)
- [The system hotkey](docs/system_hotkey/README.md)
- [The constants of the gameplay](docs/gameplay_constants/README.md)
- [The quantities](docs/quantity/README.md)
- [The race](docs/race/README.md)
- [The coordinate](docs/coordinate/README.md)
- [The identity](docs/identity/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
