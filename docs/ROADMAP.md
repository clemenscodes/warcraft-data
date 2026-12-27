# Roadmap

This document states the finished product and nothing else: no history, no progress and no dates.

## Goal

Warcraft data is the one source of the data of Warcraft III for every program that needs it: which
objects the game contains, what each of them does, and which hotkeys and positions their buttons
have. It extracts that data from an installed game, publishes it as a catalog a program links, and
contains the rules by which an editor changes a file `CustomKeys.txt` without a conflict.

## Requirements

### The catalog

- The catalog contains every unit, ability, item, upgrade and command of the supported version, with
  its names, icons, texts, positions, hotkeys, races, combat and production.
- The data comes with the dependency. A program needs neither a file nor an installed game, and the
  data always matches the version of the crate.
- A lookup by the identity of an object neither allocates nor scans, so a program may perform it many
  times a second.
- The catalog is `Send` and `Sync` and is passed by reference.
- The types that mirror the memory of the game have its exact size, alignment and representation.

### The hotkeys

- A file `CustomKeys.txt` parses, changes and serializes without losing a section.
- Every collision of a position or a hotkey is reported, for a unit and across all units, and one plan
  resolves them.
- The templates of this repository are free of conflicts.
- One program generates the default template from the catalog, and the same catalog yields the same bytes.

### The extraction

- One program reads the storage of an installed game and writes the catalog, a file or an image.
- A new version of the game needs a new extraction and no change of code, unless the game changed a
  format.
- A second extraction of the same game writes the same bytes.

### The targets

- The catalog and the hotkeys build for `x86_64-unknown-linux-gnu`, `x86_64-unknown-linux-musl`,
  `x86_64-pc-windows-gnu` and `wasm32-unknown-unknown`.
- The extraction ships for `x86_64-unknown-linux-gnu`.

## Approach

- The family `warcraft` is the catalog: a crate for every concept of the game, the use cases that list
  and search it, and the adapter that contains its document in JSON.
- The family `keybind` is the file `CustomKeys.txt`: its bindings, the command card of a unit under
  them, the conflicts, the collisions, the templates and the program that generates the default template.
- The family `extraction` is the way from the storage of the game to the document of the catalog: the
  formats of its files, the rules that parse them, the archive, the images and the program.
