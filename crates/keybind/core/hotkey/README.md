# keybind_core_hotkey

The hotkey of a binding, its token and its target. `Hotkey` in `lib.rs` is a `ValueObject` of
`domain_driven_design_application`: a letter, a function key, a virtual key, or a token for each level of an
upgrade. A `HotkeyToken` is a key an ability accepts, and a `HotkeyTarget` names the button a new
hotkey is for.

It belongs to the layer of the domain and has the tags `keybind` and `domain`. It declares no port.
Its tests are pure unit tests, run by `cargo nextest run --profile debug -p keybind_core_hotkey`.

## The book

- [The hotkey](docs/hotkey/README.md)
- [The error of a hotkey](docs/error/README.md)
- [The tokens of the levels](docs/level_tokens/README.md)
- [The token](docs/token/README.md)
- [The virtual key](docs/virtual_key/README.md)
- [The target](docs/target/README.md)
- [The role of a button](docs/button_role/README.md)
- [The identity of an ability](docs/ability_identity/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
