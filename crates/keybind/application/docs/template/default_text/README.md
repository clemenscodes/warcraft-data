# The text of the default template

`DefaultText` composes the default template from a `Catalog`, without any IO. The same catalog always yields
the same text.

The sections of the commands come first, then the abilities, the units, the upgrades with the items, and the
system hotkeys. The sections of a group are in the order of the bytes of their names, so an upper case letter
comes before every lower case one. The system hotkeys are in the order of the catalog. An object without a
button has no section.

| Line | Its source |
|---|---|
| the hotkey of a command | the file of the game, or no line |
| the hotkey of a unit | the file of the game, then the language of the game, or no line |
| the hotkey of an ability, an upgrade or an item | the file of the game, then the letter of the cell in the layout QWERTY |
| the position | the default position of the button |
| the tip and the ubertip | the texts of the object, with a comma between the levels |

A hotkey the game states as empty yields no line, and neither does the hotkey of a passive ability. An
ability also has the lines of its off state and of the research menu.
