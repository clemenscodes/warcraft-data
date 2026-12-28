# The aggregator

`Aggregator::from((archive, catalog_destination))` is the application service that extracts the catalog. It
reads the files the rules recognize, one after another in the order of the archive, composes their content
into a `CatalogRecord`, and gives the record to the port of the destination.

Every error ends the extraction before the destination receives anything, so no incomplete catalog exists.

The archive yields a file that was never downloaded as empty, which is no error by itself. A catalog without
a unit, an item, an ability or a constant of the gameplay is an error that names what is missing, so a game
without its English texts never replaces a complete catalog.

## The origin of a wrong value

A value in the document is never corrected there, because the next extraction replaces the document. It
passes these stages, and the first one with the wrong value contains the defect:

1. The file in the archive. The table in the page of the game data of `extraction_core_rule` names the file
   for every field. A value that is wrong there is wrong in the game.
2. The rule. A path it does not recognize, a column with a new name and a number in another unit lose a value
   without an error.
3. The aggregation, which resolves texts and icons, separates buttons and leaves objects out.
4. The destination, whose adapter translates the record into the one of the catalog, and the adapter that
   writes the document.

A test with a small file of the same form then shows the defect, before the code changes. An object that is
absent is found the same way: its row in the file, its entry in the game data, its record in the catalog.

## A new value

A value that a file states and the catalog lacks is a field of the type of its rule, of the record, of the record
of the catalog and of its document. The translation into the record of the catalog destructures every record, so
it does not compile until it handles a new field of the one and fills a new field of the other. A file that no rule reads needs a rule of its own.
