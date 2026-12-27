# Warcraft data

The data of Warcraft III for programs: the catalog of its objects, the hotkeys of its command cards,
and the program that extracts both from an installed game.

| Family | What it is |
|---|---|
| `crates/warcraft` | the catalog of the game: units, abilities, items, upgrades and commands, with their listings and searches |
| `crates/keybind` | the file `CustomKeys.txt`: bindings, command cards, collisions, the plan that resolves them, and the program `warcraft-keybind` that generates the default template |
| `crates/extraction` | the storage of the game, the rules that parse its files, and the program `warcraft-extractor` |

## The dev shell

```
nix develop
```

## The gate

```
nix develop --command moon ci --downstream deep --include-relations
```

`CLAUDE.md` and the files directly in `docs` are binding for everybody who changes this repository.
