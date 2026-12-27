# The column

`Column` is a column of the grid: `LeftEdge`, `LeftCenter`, `RightCenter` and `RightEdge`, with the
indices 0 to 3. `u8::from` and `usize::from` return the index of a column, and
`Column::try_from(index)` the column of an index.
