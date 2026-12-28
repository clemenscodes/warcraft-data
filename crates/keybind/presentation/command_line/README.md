# keybind_presentation_command_line

The program `warcraft-keybind`, which generates the default template of `CustomKeys.txt`.

```
cargo run --package keybind_presentation_command_line -- template
warcraft-keybind template --output default.txt
```

`template` replaces the asset of the default template in this repository, or the file `--output` names. It is
the step after every new extraction of the catalog.

It is the presentation of the hotkeys: it reaches `keybind_application` and composes the adapters of the
game, of the catalog and of the destination, never a crate of the core. It belongs to the layer of the presentation and
has the tags `keybind` and `presentation`.

Its tests run the program through its arguments, run by
`cargo nextest run --profile debug -p keybind_presentation_command_line`.

## The book

- [The arguments](docs/arguments/README.md)
- [The request](docs/arguments/request/README.md)
- [The template](docs/template/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
