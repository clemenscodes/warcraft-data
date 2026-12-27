# The queue

`AssignmentQueue::from((graph, scope))` resolves a graph and records a group for every step. It visits
the cells row by row, and for each coordinate the roles of the grids in their order. A graph alone
uses the scope of the shared slots.
