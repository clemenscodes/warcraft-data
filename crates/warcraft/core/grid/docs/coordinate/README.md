# The coordinate

`Coordinate::from((column, row))` names a button of the grid of a command card, and `column` and
`row` return its parts. A coordinate reads as its two indices with a comma between them, `3,1`, as
the files of the game spell it, and is parsed from that text.
