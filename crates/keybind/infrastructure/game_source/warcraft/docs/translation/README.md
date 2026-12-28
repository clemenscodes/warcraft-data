# The translation

`GameTranslation` is the anti-corruption layer between the record of the catalog and the record of the
game. It moves the texts and copies none a second time.

What the knowledge of the game itself decides is never computed anew here. The commands of a unit, its
effective kind, the counterparts of an ability and the commands of a unit that moves are the answers of
the `Catalog` of `warcraft_application`, and the translation gives them to the record of the game. The
races, the costs, the figures of the combat, the tiers of the units and the constants of the gameplay
have no counterpart, because no rule of a hotkey reads them.

A translation destructures its record, so a new field does not compile until the translation handles
it.
