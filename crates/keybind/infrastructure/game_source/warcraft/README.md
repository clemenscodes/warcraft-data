# keybind_infrastructure_game_source_warcraft

The port of the game filled with a source of the family `warcraft`. `GameSource` fills the driven port
`game::source::GameSource` of `keybind_application`. It reads the catalog from any
`catalog::source::CatalogSource` of `warcraft_application` and translates its record into the record of
the game the hotkeys need.

It belongs to the layer of the infrastructure, is an anti-corruption layer, and has the tags `keybind`
and `infrastructure`. The two families share no type, and only this crate knows both. Its tests touch
no file and are run by `cargo nextest run --profile debug -p keybind_infrastructure_game_source_warcraft`.

## The book

- [The source of the game](docs/game_source/README.md)
- [The translation](docs/translation/README.md)
- [The translation of a coordinate](docs/translation/coordinate/README.md)
- [The translation of a system hotkey](docs/translation/system_hotkey/README.md)
- [The translation of an object](docs/translation/object/README.md)
- [The translation of an ability](docs/translation/object/ability/README.md)
- [The translation of a unit](docs/translation/object/unit/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
