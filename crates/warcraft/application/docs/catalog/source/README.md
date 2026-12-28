# The source of the catalog

`CatalogSource` is the driven port the catalog comes from. `try_read_catalog` reads the complete
`CatalogRecord`, or returns the `CatalogSourceError` of the adapter, which states what is broken and
where. The port is synchronous, because a catalog comes from a text in memory. Every adapter is a
crate under `crates/warcraft/infrastructure/catalog/source`.
