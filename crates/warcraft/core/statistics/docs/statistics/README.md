# The statistics of a unit

`UnitStatistics` contains every figure of a unit a person compares it by. It is computed of a
`UnitStatisticsBlueprint`: the combat of the unit, the attributes and the level where it is a hero,
its evasion and the constants of the gameplay.

A hero adds the bonuses of its attributes. Every point beyond the base raises the hit points, the
mana, the armor and the damage, and every point the regeneration.

A getter returns each figure as a type of its own, so nothing takes hit points for mana.
`maybe_attack` returns the figures of the attack of an armed unit, and `maybe_hero` the attributes
of a hero.
