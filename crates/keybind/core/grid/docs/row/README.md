# The row

`Row` is a row of the grid: `Top`, `Middle` and `Bottom`, with the indices 0 to 2. `u8::from` and
`usize::from` return the index of a row, and `Row::try_from(index)` the row of an index.
