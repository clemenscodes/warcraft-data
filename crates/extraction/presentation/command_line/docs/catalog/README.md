# The catalog

`CatalogArguments` extract the catalog into a JSON document. Without `--output` it is the asset of
`warcraft_infrastructure_catalog_source_json`, relative to the current directory, so the program is started
in the root of the repository. The same installation yields the same bytes.

The directory of the document has to exist, and the program prints the path of the document. An installation
without units, items, abilities or constants of the gameplay is an error that names what is missing, and the
document remains as it is. That is usually an installation whose English texts were never downloaded.

The document is never edited by hand. It is extracted anew and committed together with the change of the code
that caused it.
