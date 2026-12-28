# keybind_infrastructure_template_catalog_memory

The port of the templates filled with the templates this repository ships. `TemplateCatalog` fills the
driven port `template::catalog::TemplateCatalog` of `keybind_application`. Its texts are part of the
program: `assets/game` has the hotkeys of the game, `assets/clemens` and `assets/neo` have a layout for
every keyboard. A read never fails. The crate reaches no file system and builds for
`wasm32-unknown-unknown`.

It belongs to the layer of the infrastructure and has the tags `keybind` and `infrastructure`. Its
tests are pure unit tests, run by
`cargo nextest run --profile debug -p keybind_infrastructure_template_catalog_memory`. They also check
`keybind_application` against the complete data of the game, which
`keybind_infrastructure_game_source_warcraft` translates: the command cards, the collisions, the
conflicts and the resolution of the default template. The texts in `tests/assets/fixtures` are the
expected results.

`warcraft-keybind template` of `keybind_presentation_command_line` writes `assets/game/default.txt` anew
after the catalog changed. A test fails as long as the asset differs from the text the catalog yields.

## The book

- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
