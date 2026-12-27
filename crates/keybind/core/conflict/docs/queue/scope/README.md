# The scope

`QueueScope::SharedSlots` lets only pinned slots and slots of several carriers win a cell, so it
resolves the conflicts across units. `QueueScope::AllSlots` lets every slot win a cell.
