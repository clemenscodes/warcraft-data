# The layout of a file

`GridLayout::from` derives the layout that a file follows. Every ability with a position and a hotkey
counts for the cell of its button with the first character of its hotkey, and the most frequent letter
is the letter of the cell. Among letters with the same count, the last one in the alphabet decides. A
cell without a letter has the letter of the default layout. The same letter may appear in several cells.
