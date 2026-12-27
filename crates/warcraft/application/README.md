# warcraft_application

The use cases on the catalog: units, abilities and commands, their listings and searches.

`unit::Units`, `ability::Abilities`, `command::Commands` and `matchup::Matchups` are the application
services. Each comes from a `Catalog`, and a clone of it costs as little as a clone of the catalog.
Their views borrow from the catalog, and a listing contains identities alone, so a program that
searches on every keystroke copies no text of the catalog.

It belongs to the layer of the application and has the tags `warcraft` and `application`. It declares
the driven port `catalog_source::CatalogSource`. Its tests use the fixture of `warcraft_core_catalog`
and are run by `cargo nextest run --profile debug -p warcraft_application`.

## The book

- [The source of the catalog](docs/catalog_source/README.md)
- [The units](docs/unit/README.md)
- [The view of a unit](docs/unit/view/README.md)
- [The filter of the units](docs/unit/filter/README.md)
- [The blueprint of a filter](docs/unit/filter/blueprint/README.md)
- [The selection of the modes](docs/unit/filter/mode_selection/README.md)
- [The error of a mode selection](docs/unit/filter/mode_selection/error/README.md)
- [The selection of the races](docs/unit/filter/race_selection/README.md)
- [The search](docs/unit/filter/search/README.md)
- [The field of a search](docs/unit/filter/search/field/README.md)
- [The text of a search](docs/unit/filter/search/text/README.md)
- [The result of a search](docs/unit/filter/search/text/result/README.md)
- [The visibility of the units](docs/unit/filter/visibility/README.md)
- [The visibility of the placeholders](docs/unit/filter/visibility/placeholder/README.md)
- [The visibility of the variants](docs/unit/filter/visibility/variant/README.md)
- [The listing of the units](docs/unit/listing/README.md)
- [The entry of a listing](docs/unit/listing/entry/README.md)
- [The group of a listing](docs/unit/listing/group/README.md)
- [The placeholders](docs/unit/listing/placeholder/README.md)
- [The rank of a unit](docs/unit/listing/rank/README.md)
- [The scope of a listing](docs/unit/listing/scope/README.md)
- [The roster](docs/unit/roster/README.md)
- [The query for the roster](docs/unit/roster/query/README.md)
- [The default unit](docs/unit/default_unit/README.md)
- [The query for the default unit](docs/unit/default_unit/query/README.md)
- [The statistics of a unit](docs/unit/statistics/README.md)
- [The query for the statistics](docs/unit/statistics/query/README.md)
- [The error of the statistics](docs/unit/statistics/error/README.md)
- [The abilities](docs/ability/README.md)
- [The view of an ability](docs/ability/view/README.md)
- [The commands](docs/command/README.md)
- [The view of a command](docs/command/view/README.md)
- [The matchups](docs/matchup/README.md)
- [The query for a matchup](docs/matchup/query/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
