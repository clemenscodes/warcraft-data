# The filter of the units

`UnitFilter` is the query for a listing. `UnitFilterBlueprint` has its parts, and
`UnitFilterBlueprint::from((race, modes))` is the filter of a browser without a search.

An empty search text lists the units of the race in the selected modes. Every other search text, even
a blank one, lists the units of every mode in the races of the search, because a program that searches
expects a unit wherever it belongs.
