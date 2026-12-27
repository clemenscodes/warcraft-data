# extraction_presentation_command_line

The program `warcraft-extractor`, which extracts the catalog, files and images of an installed game.

```
export W3_CASC="/path/to/Warcraft III/Data"
warcraft-extractor catalog
warcraft-extractor paths unitdata
warcraft-extractor files --output directory unitdata
warcraft-extractor images --output directory btnfootman
```

`--casc` names the installation instead of the variable. `catalog` replaces the document of the catalog in
this repository, or the file `--output` names. The other subcommands select paths by a part of them, in any
case.

It is the presentation of the extraction: it reaches `extraction_application` and composes the adapters of the
archive, the images and the destinations, never a crate of the core. It belongs to the layer of the
presentation and has the tags `extraction` and `presentation`.

Its tests run the program through its arguments over the storage of the tests of
`extraction_infrastructure_archive_casc`, run by
`cargo nextest run --profile debug -p extraction_presentation_command_line`.

## The book

- [The arguments](docs/arguments/README.md)
- [The request](docs/arguments/request/README.md)
- [The installation](docs/installation/README.md)
- [The error of an installation](docs/installation/error/README.md)
- [The catalog](docs/catalog/README.md)
- [The files and images](docs/files/README.md)
- [The paths](docs/paths/README.md)
- [The report](docs/report/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
