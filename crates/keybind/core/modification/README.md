# keybind_core_modification

The changes of a file: moves, hotkeys, a layout for every binding, the normal form, the export and the
resolution of conflicts. Every change consumes a `CustomKeys` and returns the next one. A change with a
further result returns a value that contains both.

A change is a value with a method `change_keys(&catalog, custom_keys)`. What the catalog and the
default file determine alone is computed once, as a `normal_form::NormalForm`.

The crate belongs to the layer of the domain and declares no port. Its tests are pure unit tests, run
by `cargo nextest run --profile debug -p keybind_core_modification`.

## The book

- [The export](docs/export/README.md)
- [The hotkey](docs/hotkey/README.md)
  - [The hotkeys of a card](docs/hotkey/card/README.md)
  - [The conflict of a hotkey](docs/hotkey/conflict/README.md)
  - [The policy for a hotkey](docs/hotkey/policy/README.md)
  - [The tiers of an upgrade](docs/hotkey/tier/README.md)
- [The layout](docs/layout/README.md)
  - [The change of a layout](docs/layout/effect/README.md)
- [The movement](docs/movement/README.md)
  - [The policy for a companion](docs/movement/companion/README.md)
  - [The policy for a displacement](docs/movement/displacement/README.md)
- [The normal form](docs/normal_form/README.md)
  - [The positions of the abilities](docs/normal_form/baseline/README.md)
  - [The import](docs/normal_form/import/README.md)
  - [The mirrors](docs/normal_form/mirror/README.md)
  - [The shops](docs/normal_form/shop/README.md)
- [The position](docs/position/README.md)
- [The resolution](docs/resolution/README.md)
  - [The phase](docs/resolution/phase/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
