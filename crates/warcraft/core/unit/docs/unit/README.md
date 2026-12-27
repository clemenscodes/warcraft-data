# The definition of a unit

`UnitDefinition` defines a unit, a hero or a building. It is made of a `UnitBlueprint`, and a getter
returns every part of it.

`has_melee_visibility` states whether the editor of the game offers the unit for a melee map.
`has_mode_visibility(mode)` states whether a list of the units of a mode contains it: a unit the
editor conceals is in no list, but a unit that is only absent from the editor, such as a mercenary
of the tavern, is.

`resolve_effective_kind` returns the kind whose commands the unit has on its command card. A worker
with a specialty, such as the militia, has the commands of a soldier.
