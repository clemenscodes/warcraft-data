# The translation

`CatalogTranslation` is the anti-corruption layer between the record of the extraction and the record of the
catalog. It borrows every identity from the record of the extraction and copies the texts.

Every translation destructures its record, so a new field of a record does not compile until the translation
handles it. An enumeration is translated variant by variant for the same reason.
