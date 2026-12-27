# The binding of an ability

`AbilityBinding` has three buttons, one for each `ButtonRole`: the button of the ability, the button of
its off state and the button that researches it. Beside them it has the icon, the icon of the off state
and the modifier. `select_button` is the button with a role, `set_button` replaces it, and
`change_button` passes it to a function that returns the new one, without a copy of its texts.

The binding reads as the lines of its section in a fixed order. The icon of the off state is parsed from
a section and has no line in the text. `overlay_base` leaves the ubertips, the icon of the off state and
the modifier of the base as they are.
