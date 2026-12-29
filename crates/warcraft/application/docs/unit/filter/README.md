# The filter of the units

`UnitFilter` is the query for a listing. `UnitFilterBlueprint` has its parts, and
`UnitFilterBlueprint::from((race, modes))` is the filter of a browser without a search.

A search text that is empty or contains only spaces is no search: the listing has the units of the
race in the selected modes. Every other search text lists the units of every mode in the races of the
search, because a program that searches expects a unit wherever it belongs.
