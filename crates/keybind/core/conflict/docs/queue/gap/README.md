# The gap

`CellGap` finds the cards on which a cell is empty although a slot to its right was at or before the
column of the cell in the file. Only such a gap is closed, so a gap that the file itself contains
remains. The nearest slot to the right fills it, unless it is pinned or collides in the cell.
