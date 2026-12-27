# warcraft_core_memory_value

The values of the memory of Warcraft III, byte for byte. A `block::MemoryBlock` is the bytes of a
value, and every other value is made from its block or from what it means: `boolean::Boolean`,
`byte::Byte`, `integer::Integer`, `float::Float`, `identifier::Identifier`, `text::Text` and
`time::Time`. A value contains its block and nothing else,
in the order of the memory, so it has the size of its bytes and an alignment of 1. A reader maps
these types onto the memory of the game, and a test of each value fixes its layout.

The crate knows nothing of the objects of the game, so a reader of the memory depends
on it alone.

Every value but the block serializes through `serde` and reads as the JSON of its value.

The crate belongs to the layer of the domain and declares no port. Its tests are pure unit tests,
run by `cargo nextest run --profile debug -p warcraft_core_memory_value`.

## The book

- [The block](docs/block/README.md)
- [The boolean](docs/boolean/README.md)
- [The byte](docs/byte/README.md)
- [The float](docs/float/README.md)
- [The identifier](docs/identifier/README.md)
- [The presence](docs/identifier/presence/README.md)
- [The integer](docs/integer/README.md)
- [The quotation](docs/quotation/README.md)
- [The text](docs/text/README.md)
- [The time](docs/time/README.md)
- [The clock](docs/time/clock/README.md)
- [The error](docs/time/clock/error/README.md)
- [The readable duration](docs/time/duration/README.md)
- [The second](docs/time/second/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
