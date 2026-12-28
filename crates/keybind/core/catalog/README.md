# keybind_core_catalog

`Catalog` is every object of the game a command card shows, with the hotkeys of the game and what a
command card asks of them. It is a `ValueObject` of `domain_driven_design_application`. It contains a
shared pointer, so a clone is cheap, and an equal pointer makes two catalogs equal at once.

`Catalog::from` receives a `CatalogBlueprint` and computes every index once. Every method returns a
borrow or a small copy. A lookup by a text neither allocates nor scans, and ignores the case of
ASCII letters. An unknown identity has no object and no list, and it is never an error.

## Whose rule it is

What the game itself knows is part of the blueprint, as the context `warcraft` answers it: the
commands of a unit, the kind of a unit, the counterparts of an ability, the commands of every unit
that moves, the swaps of the upgrades and the variants of the talents.

What follows from the command card or from the text of `CustomKeys.txt` is a rule of this crate:

- the state in which an ancient, a burrowed unit or the militia starts, and which button it then has;
- the abilities whose button the game does not show, and the icons that are passive or concealed;
- the commands that leave a menu and that learn an ability;
- the sections from which the game reads the hotkeys of a second button.

It belongs to the layer of the domain and has the tags `keybind` and `domain`. It declares no port.
The feature `fixture` offers `tests::fixture::catalog_factory` to the tests of other crates. Its
tests are pure unit tests, run by `cargo nextest run --profile debug -p keybind_core_catalog`.

## The book

- [The blueprint](docs/blueprint/README.md)
- [The content](docs/content/README.md)
- [The index of a list](docs/element_index/README.md)
- [The text of a key](docs/element_index/key_text/README.md)
- [The index of the objects](docs/object_index/README.md)
- [The units of an ability](docs/ability_unit/README.md)
- [The mirrors of the hotkeys](docs/mirror/README.md)
- [The mirror of a command](docs/mirror/command/README.md)
- [The mirror of a morph](docs/mirror/morph/README.md)
- [The ability of a unit](docs/unit_ability/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
