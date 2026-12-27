# The graph

`ConflictGraph::from((&catalog, &grids, &custom_keys))` visits the units in the order of the catalog
and makes a node of every slot with a position in the file. A graph is also collected from
`card::CarrierSlot` values.

The nodes are in the order of the role of their grid, then of the text of their identity, where
uppercase letters are before lowercase letters. An ability is before its off state. The order decides
every tie of the queue, so it is part of the result.

A graph reads as its counts, the five nodes with the most carriers and the five nodes of the highest
degree.
