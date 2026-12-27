# The definition of an ability

`AbilityDefinition` defines an ability of a unit. It is made of an `AbilityBlueprint`, and a getter
returns every part of it; a getter whose name starts with `maybe` returns a part the game leaves out
for some abilities.

An ability has up to `MAXIMUM_ABILITY_LEVEL` levels, and its cooldowns and its evasion chances have
one entry for each. `try_resolve_cooldown(level)` and `try_resolve_evasion_chance(level)` return the
entry of a level, which counts from 1, and an `AbilityLevelError` for a level the ability does not
have.

`maybe_code` is the mechanic several abilities share, and `maybe_morph_unit` the unit an ability
turns its caster into.
