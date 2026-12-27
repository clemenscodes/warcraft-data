# The binding of a command

`CommandBinding` has the hotkey, the position and the tip of a command, and the position and the tip of
its off state, each of them only where a file states it. Every setter consumes the binding and returns
the new one. `overlay_base` returns the binding with the values of a base wherever it has none.
