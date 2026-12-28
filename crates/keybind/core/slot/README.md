# keybind_core_slot

The slots of a command card and what each one contains. `SlotIdentity` is an `Identifier` of
`domain_driven_design_application` that names what a slot shows: an ability, the off state of an ability or
a command. `CommandCard` is a `ValueObject`: the grid of the buttons of a unit, with a slot or none in
each cell. `CardContext` is the card a slot belongs to.

It belongs to the layer of the domain and has the tags `keybind` and `domain`. It declares no port.
Its tests are pure unit tests, run by `cargo nextest run --profile debug -p keybind_core_slot`.
The feature `fixture` publishes `tests::fixture` to the tests of other crates.

## The book

- [The identity of a slot](docs/slot_identity/README.md)
- [The context of a card](docs/card_context/README.md)
- [The command card](docs/command_card/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
