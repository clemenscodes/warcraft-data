# extraction_infrastructure_catalog_destination_warcraft

The port of the destination filled with a destination of the family `warcraft`. `CatalogDestination`
fills the driven port `catalog_destination::CatalogDestination` of `extraction_application`. It
translates the record of an extraction into the record of `warcraft_application` and gives it to the
destination it contains, which decides the form of the document.

It belongs to the layer of the infrastructure, is an anti-corruption layer, and has the tags
`extraction` and `infrastructure`. The two families share no type, and only this crate knows both. Its
tests touch no file and are run by
`cargo nextest run --profile debug -p extraction_infrastructure_catalog_destination_warcraft`.

## The book

- [The destination](docs/catalog_destination/README.md)
- [The translation](docs/translation/README.md)
- [The translation of a coordinate](docs/translation/coordinate/README.md)
- [The translation of a system hotkey](docs/translation/system_hotkey/README.md)
- [The translation of the constants](docs/translation/gameplay_constants/README.md)
- [The translation of an object](docs/translation/object/README.md)
- [The translation of a definition](docs/translation/object/definition/README.md)
- [The translation of an ability](docs/translation/object/definition/ability/README.md)
- [The translation of an item](docs/translation/object/definition/item/README.md)
- [The translation of a unit](docs/translation/object/definition/unit/README.md)
- [The translation of the combat](docs/translation/object/definition/unit/combat/README.md)
- [The translation of a hero](docs/translation/object/definition/unit/hero/README.md)
- [The translation of a mana pool](docs/translation/object/definition/unit/mana_pool/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
