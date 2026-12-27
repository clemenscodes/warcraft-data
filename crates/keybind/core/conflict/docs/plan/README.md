# The plan

`CascadePlan::from(&queue)` lists a move for every slot whose coordinate the queue changed, in the
order of the graph. A slot that has no cell is an unresolved slot instead, and has no move.
