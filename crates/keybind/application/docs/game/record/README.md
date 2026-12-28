# The record of the game

`GameRecord` is what a `GameSource` reads. It contains what a rule of a hotkey reads and nothing else,
so it has neither a race nor a cost nor a figure of a combat.

What the game itself knows comes with the record: the commands of a unit, its effective kind, the
counterparts of an ability and the commands of a unit that moves. What only a command card needs, such
as the state in which a unit starts, the menu a command opens or the icon of an ability, is a rule of
the cores of `keybind`.
