# The weapon type

`WeaponType` is the way a weapon strikes its target. `WeaponType::from(text)` accepts the spelling
of the game in any case, and a foreign text makes `UnknownType`. `targets_ground` states whether a
unit with this weapon has the command that attacks the ground, which only artillery has.
