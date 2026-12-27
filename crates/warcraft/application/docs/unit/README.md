# The units

`Units::from(catalog)` is the application service of the units. It reads a unit, its variants, its
canonical unit, its abilities and the commands of its command card as views that borrow from the
catalog, and it handles the queries `UnitFilter`, `UnitRosterQuery`, `DefaultUnitQuery` and
`UnitStatisticsQuery`. A clone of the service shares the catalog, so a program clones it freely.
