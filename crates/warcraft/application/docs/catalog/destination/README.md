# The destination of the catalog

`CatalogDestination` is the driven port a catalog is written to. `try_write_catalog` writes a
complete `CatalogRecord`, or returns the `CatalogDestinationError` of the adapter. Every adapter is
a crate under `crates/warcraft/infrastructure/catalog/destination`.
