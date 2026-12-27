# The assignment

`Assignment` contains the coordinates of the nodes while the queue visits the cells.

1. In every cell the slots fight. The losers move to the next cell, in which they fight again. The
   losers of the last cell have no cell.
2. After the fights of a cell a gap in it pulls a slot from its right.
3. After the last cell every slot without a cell spills, the slot with the most carriers first.
