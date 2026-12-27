# The translation

`CatalogTranslation` is the anti-corruption layer between the records of the extraction and the records
of the document. It borrows every identity from the records of the extraction and copies the texts. The
order of the objects is the order of their identities without regard to case.

It destructures every record of the extraction, so a new field of a record does not compile until the
translation handles it.
