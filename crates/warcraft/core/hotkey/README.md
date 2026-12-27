# warcraft_core_hotkey

The hotkeys the game itself defines: the hotkeys of the sections of its files, and the system
hotkeys with their categories and their slots. `SectionHotkeys` and `SystemHotkey` are each a
`ValueObject` of `domain_driven_design_core`.

It belongs to the layer of the domain and has the tags `warcraft` and `domain`. It declares no port.
Its tests are pure unit tests, run by `cargo nextest run --profile debug -p warcraft_core_hotkey`.

## The book

- [The hotkeys of a section](docs/section/README.md)
- [The blueprint of a section](docs/section/blueprint/README.md)
- [The system hotkey](docs/system/README.md)
- [The blueprint of a system hotkey](docs/system/blueprint/README.md)
- [The category](docs/category/README.md)
- [The class](docs/class/README.md)
- [The context](docs/context/README.md)
- [The modifier](docs/modifier/README.md)
- [The error of a modifier](docs/modifier/error/README.md)
- [The slot](docs/slot/README.md)
- [The group of slots](docs/slot/group/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
