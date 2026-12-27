# The spill

`NodeSpill` finds the cell for a slot without one: the nearest row, then the upper row, then the cell
with the fewest incumbents, then the nearest column. The incumbents swap with the slot, so a cell is
no target where an incumbent is pinned, has no cell itself or collides at the source.
