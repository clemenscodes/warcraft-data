# warcraft_core_key

The keys of a keyboard and the buttons of a mouse as Warcraft III counts them in `CustomKeys.txt`.
`KeyCode` in `lib.rs` is any key the game accepts, and each kind of key with a character or a
sequence of its own is a value object beside it: `letter::Letter`, `digit::Digit`,
`function::FunctionKey`, `keypad::KeypadKey`, `punctuation::Punctuation` and `mouse::MouseButton`.

No value exists for a code that is no key: every conversion from a code is a `TryFrom`.

The crate belongs to the layer of the domain and declares no port. Its tests are pure unit tests,
run by `cargo nextest run --profile debug -p warcraft_core_key`.

## The book

- [The key code](docs/key_code/README.md)
- [The error](docs/error/README.md)
- [The letter](docs/letter/README.md)
- [The error of a letter](docs/letter/error/README.md)
- [The digit](docs/digit/README.md)
- [The function key](docs/function/README.md)
- [The keypad](docs/keypad/README.md)
- [The mouse](docs/mouse/README.md)
- [The punctuation](docs/punctuation/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
