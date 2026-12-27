# The phase

`CascadePhase` repeats a queue until no slot moves, for at most 32 rounds. The first phase has the
scope of the shared slots, the second the scope of all slots. Several moves of a slot are one net move
in the plan, and a slot that returns to its source has none.
