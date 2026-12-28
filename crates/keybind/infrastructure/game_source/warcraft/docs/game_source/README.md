# The source of the game

`GameSource` contains a `Catalog` of `warcraft_application` and the record it is made of, and is the
source of a game. The program reads the record once, makes the catalog of it, and gives the same
catalog to every use case that asks for one. So a program that uses both families neither reads the
document nor makes the catalog a second time, and the hotkeys know neither a document nor a file.

The program reads the record, so this source has no error of its own.
