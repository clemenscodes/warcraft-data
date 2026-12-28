# The definition of a unit

`UnitDefinition` defines a unit, a hero or a building. It is made of a `UnitBlueprint`, and a getter
returns every part of it.

`commands` are the commands the unit shows, in their order. Which commands a unit has depends on its
weapon, its race and its production, and that is knowledge of the game: the context `warcraft`
decides it, and the definition contains the result. In which cell a command appears is the rule of
`keybind_core_command_card`.
