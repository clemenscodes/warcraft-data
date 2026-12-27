# extraction_application

The use cases of the extraction: listing the paths of an archive of the game, and extracting its
files, its images and its catalog. `index::ArchiveIndex` handles the query `index::query::PathQuery`.
`extractor::Extractor` handles the commands `extractor::selection_extraction::SelectionExtraction`,
which extracts every file a selection wants, and `extractor::file_extraction::FileExtraction`, which
extracts one file. `aggregator::Aggregator` handles the command
`aggregator::catalog_extraction::CatalogExtraction`, which extracts the catalog.

A program with rules of its own, such as one that wants certain icons under other names, implements
`selection::Selection` and changes nothing here. A program that wants the files in memory fills the
port of the destination accordingly.

It belongs to the layer of the application and has the tags `extraction` and `application`. It
declares the driven ports `archive::Archive`, `image::decoder::ImageDecoder`,
`image::encoder::ImageEncoder`, `file_destination::FileDestination` and
`catalog_destination::CatalogDestination`. Its tests fill them with
fixed adapters of their own and are run by
`cargo nextest run --profile debug -p extraction_application`.

## The book

- [The archive](docs/archive/README.md)
- [The paths of an archive](docs/archive/paths/README.md)
- [The path in an archive](docs/archive/paths/path/README.md)
- [The content of a file](docs/content/README.md)
- [The images](docs/image/README.md)
- [The image decoder](docs/image/decoder/README.md)
- [The image encoder](docs/image/encoder/README.md)
- [The format of an image](docs/image/format/README.md)
- [The destination of the files](docs/file_destination/README.md)
- [The path at the destination](docs/file_destination/path/README.md)
- [The destination of the catalog](docs/catalog_destination/README.md)
- [The selection](docs/selection/README.md)
- [The pattern of a path](docs/selection/pattern/README.md)
- [The pattern of an image](docs/selection/image_pattern/README.md)
- [The targets](docs/selection/targets/README.md)
- [The target](docs/selection/targets/target/README.md)
- [The representation](docs/selection/targets/target/representation/README.md)
- [The index of an archive](docs/index/README.md)
- [The query for paths](docs/index/query/README.md)
- [The extractor](docs/extractor/README.md)
- [The composition of an extractor](docs/extractor/composition/README.md)
- [The extraction of a selection](docs/extractor/selection_extraction/README.md)
- [The extraction of a file](docs/extractor/file_extraction/README.md)
- [The report](docs/extractor/report/README.md)
- [The undecoded image](docs/extractor/report/undecoded_image/README.md)
- [The error of a decoder](docs/extractor/report/undecoded_image/error/README.md)
- [The aggregator](docs/aggregator/README.md)
- [The composition of an aggregator](docs/aggregator/composition/README.md)
- [The extraction of the catalog](docs/aggregator/catalog_extraction/README.md)
- [The error of an aggregator](docs/aggregator/error/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
