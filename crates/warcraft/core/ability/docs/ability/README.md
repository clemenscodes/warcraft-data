# The definition of an ability

`AbilityDefinition` defines an ability of a unit. It is made of an `AbilityBlueprint`, and a getter
returns every part of it; a getter whose name starts with `maybe` returns a part the game leaves out
for some abilities.

An ability has up to `MAXIMUM_ABILITY_LEVEL` levels, and its cooldowns and its evasion chances have
one entry for each.

`maybe_code` is the mechanic several abilities share, and `maybe_morph_unit` the unit an ability
turns its caster into.
