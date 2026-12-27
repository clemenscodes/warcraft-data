# The defense type

`DefenseType` is the type of the armor of a unit. `DefenseType::from(text)` accepts the spellings of
the game in any case, `small` and `light` alike, and a foreign text makes `Absence`, the type of a
unit without armor.

`DefenseType::DEFENSE_TYPES` contains every defense type in the order of the damage table of the
game.
