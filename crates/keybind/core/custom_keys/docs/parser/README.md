# The parser

`CustomKeys::from` parses a text with a `Catalog`. The identity in a header decides the kind of the
section, in this order:

1. An object of the catalog: a command has the section of a command, and any other object the section of
   an ability.
2. A system hotkey, with its class.
3. A talent, whose section is the section of an ability. A talent is no object of the catalog, but the
   game reads its section once a hero has it.

A section takes the identity from the catalog, so the case of the header in the text does not matter. A
section the catalog does not have is ignored with its fields, and so is a second section of the same
object.
