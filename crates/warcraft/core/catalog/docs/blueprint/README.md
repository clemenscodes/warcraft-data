# The blueprint

`CatalogBlueprint` has one public field for each part of a catalog: the objects, the hotkeys, the
talents, the tiers, the swaps and the constants of the gameplay. An adapter fills it, and
`Catalog::from` turns it into a catalog. Every part can be read back from the catalog.

The feature `fixture` offers `catalog_factory`, a small catalog of real objects with their real
values.
