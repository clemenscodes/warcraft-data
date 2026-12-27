# The command card

`CommandCard` is the grid of a unit with three rows of four cells. A cell contains a slot or none, and
the default card is empty. `maybe_slot` is the slot in a cell, and `slot_identities` iterates over the
slots from left to right and from top to bottom.

`try_insert_slot` returns the card with a slot in a cell, and `try_append_slot` with a slot in the first
empty cell. A card is `Copy`, so a caller still has the card where the insertion is an error.
