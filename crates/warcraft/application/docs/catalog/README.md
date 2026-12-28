# The catalog

`Catalog::from(record)` is the complete game data, and every service starts from it. A clone shares
the content, so a program clones it freely and hands it to another thread.

`objects`, `maybe_object`, `maybe_unit` and `maybe_identity` read the objects of the game,
`gameplay_constants` the constants its rules compute with, and `resolve_evasion_chance` the chance
of a unit to evade an attack.

`command_card` returns the commands of a unit, `mobile_commands` the ones of every unit that moves,
and `ability_counterparts` the abilities with the same role in another tier of the same unit.

The catalog contains no hotkeys: whoever needs them reads them from the
[record](./record/README.md).
