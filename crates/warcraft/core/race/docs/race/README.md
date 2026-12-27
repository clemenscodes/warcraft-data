# The race

`Race` is one of the races of the game. `Race::RACES` contains them in the order the game shows
them, `slug` returns the short name of a race in lower case, and a race reads as its name.

`Race::try_from(text)` accepts the slug and the name in any case and with spaces around it.
