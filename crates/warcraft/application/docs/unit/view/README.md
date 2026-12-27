# The view of a unit

`UnitView` borrows a unit from the catalog and is `Copy`, so a program that draws many units
allocates nothing. `display_name` is "(unnamed)" for a unit without a name. `effective_kind` is the
kind a listing groups the unit under. It differs from `kind` for a special worker, which counts as a
soldier.
