# warcraft_core_player

The players of a game of Warcraft III, as a replay and the memory of the game describe them. Each
value that the game stores in a byte is made from a `byte::Byte` of `warcraft_core_memory_value`,
and a byte the game does not define becomes the default the page of the value names.

Each of these values is a single byte with the value the game gives it, and `Byte::from(value)`
yields that byte. A reader maps the types onto the memory of the game, and a test of each fixes its
size, its alignment and its bytes.

The values serialize under the names of the game, such as `Playing`, which differ from the names in
the code where the name of the game is no noun.

The crate belongs to the layer of the domain and declares no port. Its tests are pure unit tests,
run by `cargo nextest run --profile debug -p warcraft_core_player`.

## The book

- [The color](docs/color/README.md)
- [The channel](docs/color/channel/README.md)
- [The difficulty](docs/difficulty/README.md)
- [The game type](docs/game_type/README.md)
- [The campaign](docs/game_type/campaign/README.md)
- [The custom game](docs/game_type/custom_game/README.md)
- [The melee game](docs/game_type/melee/README.md)
- [The name](docs/name/README.md)
- [The occupant](docs/occupant/README.md)
- [The race](docs/race/README.md)
- [The race preference](docs/race/preference/README.md)
- [The result](docs/result/README.md)
- [The slot](docs/slot/README.md)
- [The team](docs/team/README.md)
- [The player of a team](docs/team/player/README.md)
- [The roster](docs/team/roster/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
