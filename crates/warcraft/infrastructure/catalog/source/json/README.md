# warcraft_infrastructure_catalog_source_json

The port of the catalog filled from the document of the game data in JSON. `CatalogSource` fills the
driven port `catalog::source::CatalogSource` of `warcraft_application`. `CatalogSource::from(())` reads
the document this crate embeds, `assets/game/catalog.json`, and `CatalogSource::from(text)` a text of
the caller. The text is `&'static str`, because an identity of the catalog borrows from it. The crate
reaches no file system and builds for `wasm32-unknown-unknown`.

`document::CatalogDocument` and its parts are public, because
`warcraft_infrastructure_catalog_destination_json` writes the same document. The page of the document
states its schema. It converts into a `CatalogRecord` of `warcraft_application` and back.

It belongs to the layer of the infrastructure and has the tags `warcraft` and `infrastructure`. Its
tests are pure unit tests, run by
`cargo nextest run --profile debug -p warcraft_infrastructure_catalog_source_json`.

## The book

- [The document](docs/document/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
