# The modifier of an ability

`AbilityModifier` is the key a player presses with the hotkey of an ability. It is parsed from `Alt`,
`Ctrl`, `Ctrl_or_Alt` or `Shift` in any case, and reads as that text. A space around the text is an
error, unlike in the modifier of a system hotkey.
