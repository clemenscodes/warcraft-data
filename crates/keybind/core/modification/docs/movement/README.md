# The movement

`SlotMove::from((layout, slot_identities, source_slot, target))` moves a slot of a card to a cell. The
slot at the target moves to the source, and an off state in the cell of its ability moves with it. The
counterparts of both abilities take their positions.

A move changes nothing where the slot is in the cell already, and where the cell contains the off
state of another ability alone.
