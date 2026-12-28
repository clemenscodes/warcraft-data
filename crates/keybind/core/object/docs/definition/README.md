# The definition

`ObjectDefinition` contains the definition of a unit, an ability, an upgrade or a command, and is
made of any of them with `ObjectDefinition::from`. An item has nothing a command card reads beside
its texts and its icons, so its definition is empty. `maybe_unit`, `maybe_ability`, `maybe_upgrade`
and `maybe_command` return the definition where it is of that kind.
