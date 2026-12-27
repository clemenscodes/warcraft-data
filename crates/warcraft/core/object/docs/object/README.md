# The object

`Object` is anything the game defines under an identity: a unit, an ability, an upgrade, an item or
a command. It is made of an `ObjectBlueprint`, and its identity separates it from every other
object.

`names` and `icons` return its names and the paths of its icons, `maybe_race` its race, `text` its
tooltips and `definition` what only its kind has. `kind` follows from the definition.

`maybe_tip` and `maybe_ubertip` return the tooltip of its first level, and where the object has no
text of its own, the tooltip of its definition. `maybe_default_button_position` and
`maybe_default_research_button_position` do the same for the positions of its buttons.

`has_visible_icon` states whether an editor can show an icon of the object, and `has_passive_icon`
whether its first icon is the one of a passive ability.
