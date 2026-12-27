# The layout

`GridLayout` has a letter for each cell of the grid of a command card, so the button in a cell has the
hotkey a player finds at the same position of the keyboard. The default is the left block of a
keyboard in QWERTY. `COLUMN_COUNT`, `ROW_COUNT` and `CELL_COUNT` state the size of the grid, and
`coordinates` iterates over its cells from left to right and from top to bottom.

`letter` is the letter of a cell, and `maybe_coordinate` the cell of a letter. `swap_letters` returns
the layout with the letters of two cells exchanged. `assign_letter` returns it with a letter in a
cell; where another cell already has that letter, that cell receives the letter it replaces, so no
letter appears twice.

A layout reads as its letters in the order of the cells, `QWERASDFZXCV`, and is parsed from that text
in any case.

`map_letters` returns the layout with every letter replaced by the result of a function, which receives
the cell and its letter. It accepts the same letter in several cells.
