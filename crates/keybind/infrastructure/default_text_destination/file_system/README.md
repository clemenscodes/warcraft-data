# keybind_infrastructure_default_text_destination_file_system

The port of the destination of the default template filled with a file. `DefaultTextDestination` fills the driven
port `template::default_text::destination::DefaultTextDestination` of `keybind_application`. It writes the text into the file
whose path it contains.

It belongs to the layer of the infrastructure and has the tags `keybind` and `infrastructure`. Its tests write
into the temporary directory of the system, run by
`cargo nextest run --profile debug -p keybind_infrastructure_default_text_destination_file_system`.

## The book

- [The destination](docs/default_text_destination/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
