# The category

`SystemHotkeyCategory` is a group of system hotkeys an editor shows together. `CATEGORIES` contains
the categories in the order of the editor, `maybe_caption` returns the introduction of a category,
and a category reads as its title.

`select_hotkeys(system_hotkeys)` returns the hotkeys of a category: those of a group of slots in the
order of the slots, and those of a class in the order of the argument. The general commands are the
hotkeys of the class `Game` without the inventory and the selection of heroes.
