# keybind_core_system_hotkey

The hotkeys the game itself defines: the hotkeys of the sections of its files, and the system
hotkeys with their classes, their modifiers and their contexts. `SectionHotkeys` and `SystemHotkey` are each a
`ValueObject` of `domain_driven_design_application`.

It belongs to the layer of the domain and has the tags `keybind` and `domain`. It declares no port.
Its tests are pure unit tests, run by `cargo nextest run --profile debug -p keybind_core_system_hotkey`.

## The book

- [The hotkeys of a section](docs/section/README.md)
- [The blueprint of a section](docs/section/blueprint/README.md)
- [The system hotkey](docs/system/README.md)
- [The blueprint of a system hotkey](docs/system/blueprint/README.md)
- [The class](docs/class/README.md)
- [The context](docs/context/README.md)
- [The modifier](docs/modifier/README.md)
- [The error of a modifier](docs/modifier/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
