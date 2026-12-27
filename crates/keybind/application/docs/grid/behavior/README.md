# The behavior of a grid

`GridBehavior` states how a grid reacts to a move of a slot. In the command card an off state moves
with its ability. The research menu has positions and hotkeys of its own and no off state. The
alternate form of a structure moves its slots alone. `configure_move` gives a `SlotMove` these
policies.
