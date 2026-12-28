# The figures of a unit

`UnitStatistics` contains every figure of a unit a person compares it by. It is computed of a
`UnitStatisticsBlueprint`, or of a unit of the catalog by the query of `Units`. A getter returns
each figure as a type of its own, so nothing takes hit points for mana.

`maybe_attack` returns the figures of the attack of an armed unit, and `maybe_hero` the attributes
of a hero.
