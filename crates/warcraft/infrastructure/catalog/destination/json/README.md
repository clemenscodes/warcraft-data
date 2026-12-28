# warcraft_infrastructure_catalog_destination_json

The port of the destination of the catalog filled with the document of the game data in JSON.
`CatalogDestination` fills the driven port `catalog::destination::CatalogDestination` of
`warcraft_application`. It turns the record of a catalog into the document whose schema
`warcraft_infrastructure_catalog_source_json` states, and writes it into the file whose path it
contains.

It belongs to the layer of the infrastructure and has the tags `warcraft` and `infrastructure`. Its
tests write into the temporary directory of the system, run by
`cargo nextest run --profile debug -p warcraft_infrastructure_catalog_destination_json`.

## The book

- [The destination](docs/catalog_destination/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
