# extraction_application

The use cases of the extraction: listing the paths of an archive of the game, and extracting its
files, its images and its catalog. `index::ArchiveIndex` handles the query `index::query::PathQuery`.
`extractor::Extractor` handles the commands `extractor::selection_extraction::SelectionExtraction`,
which extracts every file a selection wants, and `extractor::file_extraction::FileExtraction`, which
extracts one file. `aggregator::Aggregator` handles the command
`aggregator::catalog_extraction::CatalogExtraction`, which extracts the catalog.

`table::Table` reads a table of the game for a program that wants more of it than the catalog contains.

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
- [The size of an image](docs/image/size/README.md)
- [The color space](docs/image/color_space/README.md)
- [The error of an image](docs/image/error/README.md)
- [The picture of Blizzard](docs/image/blizzard_picture/README.md)
- [The error of a picture](docs/image/blizzard_picture/error/README.md)
- [The table](docs/table/README.md)
- [The columns](docs/table/column/README.md)
- [The key of a column](docs/table/column/key/README.md)
- [The row](docs/table/row/README.md)
- [The key of a row](docs/table/row/key/README.md)
- [The view of a row](docs/table/row/view/README.md)
- [The destination of the files](docs/file_destination/README.md)
- [The path at the destination](docs/file_destination/path/README.md)
- [The destination of the catalog](docs/catalog_destination/README.md)
- [The record of the catalog](docs/catalog_destination/record/README.md)
- [The coordinate](docs/catalog_destination/record/coordinate/README.md)
- [The column](docs/catalog_destination/record/coordinate/column/README.md)
- [The row of the grid](docs/catalog_destination/record/coordinate/row/README.md)
- [The race](docs/catalog_destination/record/race/README.md)
- [The hotkeys of a section](docs/catalog_destination/record/section_hotkeys/README.md)
- [The system hotkey](docs/catalog_destination/record/system_hotkey/README.md)
- [The class of a system hotkey](docs/catalog_destination/record/system_hotkey/class/README.md)
- [The modifier](docs/catalog_destination/record/system_hotkey/modifier/README.md)
- [The talent](docs/catalog_destination/record/talent/README.md)
- [The swap of units](docs/catalog_destination/record/unit_swap/README.md)
- [The constants of the gameplay](docs/catalog_destination/record/gameplay_constants/README.md)
- [The bonuses](docs/catalog_destination/record/gameplay_constants/bonuses/README.md)
- [The bonuses of agility](docs/catalog_destination/record/gameplay_constants/bonuses/agility/README.md)
- [The bonuses of intelligence](docs/catalog_destination/record/gameplay_constants/bonuses/intelligence/README.md)
- [The bonuses of strength](docs/catalog_destination/record/gameplay_constants/bonuses/strength/README.md)
- [The damage matrix](docs/catalog_destination/record/gameplay_constants/damage_matrix/README.md)
- [The object](docs/catalog_destination/record/object/README.md)
- [The definition](docs/catalog_destination/record/object/definition/README.md)
- [The ability](docs/catalog_destination/record/object/definition/ability/README.md)
- [The class of an ability](docs/catalog_destination/record/object/definition/ability/class/README.md)
- [The off state](docs/catalog_destination/record/object/definition/ability/off_state/README.md)
- [The command](docs/catalog_destination/record/object/definition/command/README.md)
- [The item](docs/catalog_destination/record/object/definition/item/README.md)
- [The class of an item](docs/catalog_destination/record/object/definition/item/class/README.md)
- [The upgrade](docs/catalog_destination/record/object/definition/upgrade/README.md)
- [The unit](docs/catalog_destination/record/object/definition/unit/README.md)
- [The kind of a unit](docs/catalog_destination/record/object/definition/unit/kind/README.md)
- [The mode of a unit](docs/catalog_destination/record/object/definition/unit/mode/README.md)
- [The specialty of a unit](docs/catalog_destination/record/object/definition/unit/specialty/README.md)
- [The mana pool](docs/catalog_destination/record/object/definition/unit/mana_pool/README.md)
- [The editor](docs/catalog_destination/record/object/definition/unit/editor/README.md)
- [The presence in the editor](docs/catalog_destination/record/object/definition/unit/editor/presence/README.md)
- [The visibility in the editor](docs/catalog_destination/record/object/definition/unit/editor/visibility/README.md)
- [The combat](docs/catalog_destination/record/object/definition/unit/combat/README.md)
- [The attack](docs/catalog_destination/record/object/definition/unit/combat/attack/README.md)
- [The attack type](docs/catalog_destination/record/object/definition/unit/combat/attack/attack_type/README.md)
- [The weapon type](docs/catalog_destination/record/object/definition/unit/combat/attack/weapon_type/README.md)
- [The defense type](docs/catalog_destination/record/object/definition/unit/combat/defense_type/README.md)
- [The regeneration type](docs/catalog_destination/record/object/definition/unit/combat/regeneration_type/README.md)
- [The attributes of a hero](docs/catalog_destination/record/object/definition/unit/hero/README.md)
- [The base of the attributes](docs/catalog_destination/record/object/definition/unit/hero/base/README.md)
- [The growth of the attributes](docs/catalog_destination/record/object/definition/unit/hero/growth/README.md)
- [The primary attribute](docs/catalog_destination/record/object/definition/unit/hero/primary_attribute/README.md)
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
- [The aggregation](docs/aggregator/aggregation/README.md)
- [The error of an aggregation](docs/aggregator/aggregation/error/README.md)
- [The source file](docs/aggregator/source_file/README.md)
- [The error of a source file](docs/aggregator/source_file/error/README.md)
- [The extraction of the catalog](docs/aggregator/catalog_extraction/README.md)
- [The error of an aggregator](docs/aggregator/error/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
