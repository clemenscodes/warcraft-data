# The combat

`CombatDocument` contains the `hit_points`, the `hit_point_regeneration` and the `armor` in
thousandths, the `regeneration_type`, the `defense_type`, the `attack` and the `mana_pool`. A unit
without an attack or without mana has no such field. It converts into a `CombatRecord` and back.
