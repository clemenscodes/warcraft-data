# The destination

`CatalogDestination::from(destination)` contains a destination of the catalog, any adapter of the port
`catalog::destination::CatalogDestination` of `warcraft_application`. `try_write_catalog` translates the record
of the extraction and gives the translation to that destination.

The error of the contained destination is the error of this adapter, because a translation never fails.
