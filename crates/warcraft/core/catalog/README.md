# warcraft_core_catalog

`Catalog` is the immutable value the application of the family starts from: every object of the game,
its constants, and what follows from them. It is a `ValueObject` of `domain_driven_design_application`. It
contains a shared pointer, so a clone is cheap, and an equal pointer makes two catalogs equal at
once.

`Catalog::from` receives a `CatalogBlueprint` and computes every index once. Every method returns a
borrow or a small copy. A lookup by a text neither allocates nor scans, and ignores the case of
ASCII letters. An unknown identity has no object, no list and no rank, and it is never an error.

It belongs to the layer of the domain and has the tags `warcraft` and `domain`. It declares no port.
The feature `fixture` offers `tests::fixture::catalog_factory` to the tests of `warcraft_application`. Its
tests are pure unit tests, run by `cargo nextest run --profile debug -p warcraft_core_catalog`.

## The book

- [The blueprint](docs/blueprint/README.md)
- [The content](docs/content/README.md)
- [The text of the names](docs/name_text/README.md)
- [The index of the objects](docs/object_index/README.md)
- [The tiers of a unit](docs/tier/README.md)
- [The variants of a unit](docs/variant/README.md)
- [The evidence of the tiers](docs/variant/evidence/README.md)
- [The disjoint sets](docs/variant/disjoint_set/README.md)
- [The graph of the tiers](docs/variant/graph/README.md)
- [The command card](docs/command_card/README.md)
- [The rank of a structure](docs/structure_rank/README.md)
- [The indexes of the abilities](docs/ability/README.md)
- [The counterparts of an ability](docs/ability/counterpart/README.md)
- [The role of an ability](docs/ability/counterpart/role/README.md)
- [The text of the abilities](docs/ability/text/README.md)
- [The units of an ability](docs/ability/unit/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
