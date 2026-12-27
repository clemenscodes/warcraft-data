# The grids of a catalog

`CatalogGrids` contains the `UnitGrids` of every unit of a catalog, in the order of the identities of the
units. The search for conflicts and the reports of the collisions read the same grids, so a caller computes
them once for a catalog and passes them along. The lookup of a unit neither allocates nor scans.
