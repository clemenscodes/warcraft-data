# extraction_core_record

The records of the objects an archive yields, before they are a catalog.

The definitions of `warcraft_core_*` name an object by `ObjectIdentity`, whose text is `'static`. A
text parsed from an archive never is, so an extraction cannot make such a definition. This crate
repeats of the definitions only what contains an identity:

- `UnitRecord`, `AbilityRecord`, `ItemRecord`, `SystemHotkeyRecord`, `TalentRecord` and
  `UnitSwapRecord` have the fields of their definition, with a `RecordIdentity` wherever the
  definition has an `ObjectIdentity`.
- Everything without an identity is the type of the catalog itself, such as `UnitCombat`,
  `HeroAttributes`, `OffState`, `UpgradeDefinition`, `CommandDefinition`, `SectionHotkeys` and
  `GameplayConstants`.

A record is a blueprint: it has public fields and no rule, and whoever parses fills it. `CatalogRecord`
is the whole of them, the result of the aggregation and the input of the destination of the catalog.

It belongs to the layer of the domain and has the tags `extraction` and `domain`. It declares no
port. Its tests are pure unit tests, run by
`cargo nextest run --profile debug -p extraction_core_record`.

## The book

- [The record of the catalog](docs/catalog/README.md)
- [The objects](docs/objects/README.md)
- [The system hotkey](docs/system_hotkey/README.md)
- [The identity](docs/identity/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
