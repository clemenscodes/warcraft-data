# keybind_core_collision

The reports of the collisions of a file. `UnitCollisionReport` is a `ReadModel` of
`domain_driven_design_application` with the collisions of every unit on its own grids: several slots in one cell,
and several slots with one letter. `CrossUnitCollisionReport` contains the collisions of slots that several
units share, one `PositionGroup` for each set of units such slots connect. `CollisionSummary` counts both.

A report is computed with `From` a catalog, its `CatalogGrids` and the `CustomKeys`. The grids are computed
once for a catalog and passed to both reports, and the summary reads the reports instead of the file. Every
report contains the names it shows and formats as a text.

It belongs to the layer of the domain and has the tags `keybind` and `domain`. It declares no port.
Its tests are pure unit tests over the fixture of the catalog, run by
`cargo nextest run --profile debug -p keybind_core_collision`.

## The book

- [The report of the units](docs/unit_report/README.md)
- [The report across units](docs/cross_unit_report/README.md)
- [The summary of the collisions](docs/collision_summary/README.md)
- [The names of a catalog](docs/catalog_names/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
