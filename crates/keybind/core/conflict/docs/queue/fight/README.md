# The fight

`CellFight` splits the slots of a cell into components, since slots without a card in common are free
to share a cell. In a component the anchor wins:

1. a pinned slot before any other,
2. then the slot with more carriers,
3. then, for slots of several carriers, the first in the graph,
4. and for slots of a single carrier the slot of the lower rank, then the last in the graph.

The neighbors of the anchor move. The remainder of the component fights on without the anchor.
