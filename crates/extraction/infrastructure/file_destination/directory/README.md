# extraction_infrastructure_file_destination_directory

The port of the extracted files filled with a directory of the file system. `FileDestination` fills the
driven port `file_destination::FileDestination` of `extraction_application`. It creates every file of
an extraction below one directory and never outside it, because the paths come from the archive of the
game and nobody vouches for them.

It belongs to the layer of the infrastructure and has the tags `extraction` and `infrastructure`. Its
tests write into the temporary directory of the system, run by
`cargo nextest run --profile debug -p extraction_infrastructure_file_destination_directory`.

## The book

- [The destination](docs/file_destination/README.md)
- [The relative path](docs/relative_path/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
