# keybind_core_command_card

The grids of the units: which buttons a unit shows and in which cell the game gives each one. `UnitGrids`
is a `ReadModel` of `domain_driven_design_application` with a `CommandGrid` for every `GridRole` of a unit: the
main command card, the menu of the structures of a worker, the uprooted form of an ancient and the skill
tree of a hero. `CatalogGrids` contains the grids of every unit of a catalog. It is computed once with
`From<&Catalog>` and passed along; its clone shares the grids.

`ReplacementUnits` contains the units that replace the trained units of a structure after an upgrade.
`SlotName` is the name a report or a view shows for a slot. `BindingOverview` groups the bindings of a file by the units that show them and converts back to the
bindings of the file.

It belongs to the layer of the domain and has the tags `keybind` and `domain`. It declares no port.
Its tests are pure unit tests over the fixture of the catalog, run by
`cargo nextest run --profile debug -p keybind_core_command_card`.

## The book

- [The grids of a catalog](docs/catalog_grids/README.md)
- [The grids of a unit](docs/unit_grids/README.md)
- [The command grid](docs/command_grid/README.md)
- [The role of a grid](docs/grid_role/README.md)
- [The replacement units](docs/replacement_units/README.md)
- [The name of a slot](docs/slot_name/README.md)
- [The overview of the bindings](docs/binding_overview/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
