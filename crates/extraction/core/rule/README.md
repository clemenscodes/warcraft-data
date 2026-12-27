# extraction_core_rule

The rules that recognize a file of the archive and parse it.

`GameData` is the result of every rule. Whoever reads an archive asks `GameData::recognizes_path()` for
each path, makes a `SourceFile` from the bytes of the files it accepts, and appends them one after
another with `append_file()`. The aggregation reads the fields.

A type is a rule through the trait `Rule`: it recognizes paths, parses a file into itself, and merges with
what an earlier file has stated. Path, format and merge of a file live with the type they fill, and a new
rule is a new type and a field of `GameData`.

Parsing cannot fail. The files of the game contain values that are no numbers and rows without an
identity, and the rule leaves out what it cannot read. The one error is a file that is no text.

It belongs to the layer of the domain and has the tags `extraction` and `domain`. It declares no port and
performs no input or output: the formats come from `extraction_core_section` and `extraction_core_table`.
Its tests are pure unit tests, run by
`cargo nextest run --profile debug -p extraction_core_rule`.

## The book

- [The game data](docs/game_data/README.md)
- [The entries](docs/entries/README.md)
- [The rules of abilities](docs/ability/README.md)
- [The rules of units](docs/unit/README.md)
- [The rules of items](docs/item/README.md)
- [The rules of upgrades](docs/upgrade/README.md)
- [The rules of hotkeys](docs/hotkey/README.md)
- [The rules of every object](docs/object/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
