# The hotkey

`Hotkey` is parsed from the value of a field of `CustomKeys.txt` and reads as that value:

| Text | Hotkey |
|---|---|
| `Q` | a letter, in any case |
| `F5` | a function key from F1 to F12, in any case |
| `27` | a virtual key, by its code |
| `Q,W,E` | a token for each level of an upgrade |

A hotkey is also made of a letter, a function key, a virtual key, a token, or of a token and a count
of levels, which repeats the token for each level. The game accepts up to four levels, so a higher
count makes four, and a count below two makes the token alone.

`maybe_first_token` is the token of the first level, and `count_levels` counts the levels.
`has_grid_compatibility` states whether a letter of the grid may replace the hotkey: a hotkey that is
the key Esc or a button of the mouse stays.
