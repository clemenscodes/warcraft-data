# keybind_core_editor_history

The history of an editor of keybinds. `EditorHistory` in `lib.rs` is an `Entity` and an
`AggregateRoot` of `domain_driven_design_core`. It contains the present `snapshot::EditorSnapshot`,
the snapshots an undo restores and the snapshots a redo restores. Every change consumes a history
and returns the next one.

The crate belongs to the layer of the domain and declares no port. Its tests are pure unit tests,
run by `cargo nextest run --profile debug -p keybind_core_editor_history`.

## The book

- [The editor history](docs/editor_history/README.md)
- [The identity](docs/identity/README.md)
- [The snapshot](docs/snapshot/README.md)
- [The stack](docs/stack/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
