# warcraft_core_text

The texts of the objects of Warcraft III and what a person reads in them. `tip::Tip` and
`description::Description` contain a text with the markup of the game. A tip and a description
convert into the `line::TextLines` a person reads, and a tip converts into its
`tip::title::TipTitle`. `color_code::ColorlessText` is any text of the game without its color codes.

The crate belongs to the layer of the domain and declares no port. Its tests are pure unit tests,
run by `cargo nextest run --profile debug -p warcraft_core_text`.

## The book

- [The color code](docs/color_code/README.md)
- [The description](docs/description/README.md)
- [The placeholder](docs/description/placeholder/README.md)
- [The space](docs/description/space/README.md)
- [The level marker](docs/level_marker/README.md)
- [The line](docs/line/README.md)
- [The tip](docs/tip/README.md)
- [The title](docs/tip/title/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
