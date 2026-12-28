# The definition of an ability

`AbilityDefinition` defines an ability of a unit. It is made of an `AbilityBlueprint`, and a getter
returns every part of it; a getter whose name starts with `maybe` returns a part the game leaves out
for some abilities.

`maybe_code` is the mechanic several abilities share, and `maybe_morph_unit` the unit an ability
turns its caster into. `counterparts` are the abilities that have the same role in another tier of
the same unit. Which ones they are is knowledge of the game, so the context `warcraft` decides it and
the definition contains the result.
